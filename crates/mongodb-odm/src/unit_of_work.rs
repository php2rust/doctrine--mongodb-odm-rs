//! `Doctrine\ODM\MongoDB\UnitOfWork`.
//!
//! It tracks the documents the document manager knows, computes what changed, and writes the changes on
//! `commit()` (inserts, upserts, updates and deletions per class, with the
//! lifecycle events of `Utility\LifecycleEventManager`).
//!
//! Documents are told apart by object identity (`spl_object_id()`: the
//! address of the shared object here); the unit of work keeps every
//! document it tracks alive until it is detached or cleared, so an address
//! is never reused for another document meanwhile.
//!
//! Differences from upstream (see the README):
//! - a changed `EmbedMany`/`ReferenceMany` collection is written whole
//!   with `$set` (upstream's `CollectionPersister` uses `$push`/`$pullAll`
//!   per strategy); the stored array is the same;
//! - collections are loaded when their owner is hydrated;
//! - versioning, locking, `merge()`, `NOTIFY` change tracking and
//!   transactional flushes are not ported.
//!
//! Upstream: doctrine/mongodb-odm src/UnitOfWork.php src/Utility/LifecycleEventManager.php

#![expect(
    clippy::disallowed_types,
    reason = "documents are PHP objects (shared handles) and metadata is shared with the factory"
)]

use std::collections::HashMap;
use std::fmt::{self, Write as _};
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use php_value::{Key, Object, PhpArray, Thrown, Value, compare};
use php2rust_doctrine_event_manager::EventArgs;
use php2rust_doctrine_persistence::php_reflection::{self, ReflectionClass, ReflectionProperty};

use crate::document_manager::DocumentManager;
use crate::event::{
    self, LifecycleEventArgs, ManagerEventArgs, OnClearEventArgs, PreUpdateEventArgs,
};
use crate::mapping::class_metadata::{
    self, ClassMetadata, GENERATOR_TYPE_AUTO, GENERATOR_TYPE_NONE, MANY, ONE,
};
use crate::object::{self, Call, DocumentObject};
use crate::persistent_collection::{self, PersistentCollection};
use crate::persisters::document_persister::DocumentPersister;
use crate::poison::IgnorePoison;
use crate::{hydrator, mongodb_exception, types, util};

/// `UnitOfWork::STATE_MANAGED`.
pub const STATE_MANAGED: i64 = 1;
/// `UnitOfWork::STATE_NEW`.
pub const STATE_NEW: i64 = 2;
/// `UnitOfWork::STATE_DETACHED`.
pub const STATE_DETACHED: i64 = 3;
/// `UnitOfWork::STATE_REMOVED`.
pub const STATE_REMOVED: i64 = 4;

/// The query hints the unit of work reads (`Query::HINT_REFRESH`,
/// `Query::HINT_READ_ONLY`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's query hints, independent flags"
)]
pub struct Hints {
    /// `Query::HINT_REFRESH`: overwrite managed documents with the data.
    pub refresh: bool,
    /// `Query::HINT_READ_ONLY`: new, unmanaged documents.
    pub read_only: bool,
}

/// An object's `spl_object_id()`.
pub type Oid = usize;

/// Documents in scheduling order, by object identity.
#[derive(Debug, Default, Clone)]
struct Scheduled(Vec<(Oid, Object)>);

impl Scheduled {
    fn contains(&self, oid: Oid) -> bool {
        self.0.iter().any(|(o, _)| *o == oid)
    }

    fn insert(&mut self, oid: Oid, document: Object) {
        if !self.contains(oid) {
            self.0.push((oid, document));
        }
    }

    fn remove(&mut self, oid: Oid) {
        self.0.retain(|(o, _)| *o != oid);
    }

    fn objects(&self) -> Vec<Object> {
        self.0.iter().map(|(_, d)| d.clone()).collect()
    }

    const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn clear(&mut self) {
        self.0.clear();
    }
}

/// A class and its documents, for one commit action.
type ClassDocuments = (Arc<ClassMetadata>, Vec<Object>);

/// `[$mapping, $parent, $propertyPath]`.
pub type ParentAssociation = (PhpArray, Option<Object>, String);

#[derive(Default)]
struct State {
    /// `$identityMap`: class => serialized id => document, in order.
    identity_map: Vec<(String, Vec<(String, Object)>)>,
    document_identifiers: HashMap<Oid, Value>,
    original_document_data: HashMap<Oid, PhpArray>,
    document_change_sets: HashMap<Oid, PhpArray>,
    document_states: HashMap<Oid, i64>,
    scheduled_for_synchronization: Vec<(String, Scheduled)>,
    insertions: Scheduled,
    upserts: Scheduled,
    updates: Scheduled,
    deletions: Scheduled,
    orphan_removals: Scheduled,
    parent_associations: HashMap<Oid, ParentAssociation>,
    embedded_documents_registry: HashMap<Oid, Object>,
    visited_collections: Vec<Object>,
    commits_in_progress: usize,
    /// Every document with a state, kept alive (see the module docs).
    objects: HashMap<Oid, Object>,
}

impl State {
    fn identity_slot(&mut self, class: &str) -> &mut Vec<(String, Object)> {
        if let Some(index) = self.identity_map.iter().position(|(c, _)| c == class) {
            return &mut self.identity_map[index].1;
        }
        self.identity_map.push((class.to_owned(), Vec::new()));
        let last = self.identity_map.len() - 1;
        &mut self.identity_map[last].1
    }

    fn identity_get(&self, class: &str, id: &str) -> Option<Object> {
        self.identity_map
            .iter()
            .find(|(c, _)| c == class)
            .and_then(|(_, docs)| docs.iter().find(|(i, _)| i == id))
            .map(|(_, d)| d.clone())
    }
}

/// `UnitOfWork`.
pub struct UnitOfWork {
    dm: Weak<DocumentManager>,
    state: Mutex<State>,
}

impl fmt::Debug for UnitOfWork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let commits_in_progress = self.lock().commits_in_progress;
        f.debug_struct("UnitOfWork")
            .field("size", &self.size())
            .field("commits_in_progress", &commits_in_progress)
            .finish_non_exhaustive()
    }
}

/// `serialize($id)`: a key for the identity map.
pub fn serialize_id(id: &Value) -> String {
    match id {
        Value::Null => "N;".to_owned(),
        Value::Bool(b) => format!("b:{};", i32::from(*b)),
        Value::Int(i) => format!("i:{i};"),
        Value::Float(f) => format!("d:{f};"),
        Value::String(s) => format!("s:{}:\"{}\";", s.len(), s.to_string_lossy()),
        Value::Array(array) => {
            let mut out = format!("a:{}:{{", array.len());
            for (key, value) in array.iter() {
                let _ = match key {
                    Key::Int(i) => write!(out, "i:{i};"),
                    Key::Str(s) => write!(out, "s:{}:\"{}\";", s.len(), s.to_string_lossy()),
                };
                out.push_str(&serialize_id(value));
            }
            out.push('}');
            out
        }
        Value::Object(object) => object.to_php_string().map_or_else(
            || {
                format!(
                    "O:{}:{};",
                    object.class(),
                    serialize_id(&Value::Array(object.properties()))
                )
            },
            |text| format!("O:{}:\"{}\";", object.class(), text.to_string_lossy()),
        ),
        Value::Resource(_) => "i:0;".to_owned(),
    }
}

fn oid(document: &Object) -> Oid {
    util::object_id(document)
}

/// `$this->objToStr($obj)`.
fn obj_to_str(document: &Object) -> String {
    document.to_php_string().map_or_else(
        || format!("{}@{}", document.class(), oid(document)),
        |s| s.to_string_lossy().into_owned(),
    )
}

impl UnitOfWork {
    /// `new UnitOfWork($dm, $evm, $hydratorFactory)`.
    pub fn new(dm: Weak<DocumentManager>) -> Self {
        Self {
            dm,
            state: Mutex::new(State::default()),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().ignore_poison()
    }

    fn dm(&self) -> Result<Arc<DocumentManager>, Thrown> {
        self.dm
            .upgrade()
            .ok_or_else(mongodb_exception::document_manager_closed)
    }

    fn metadata(&self, document: &Object) -> Result<Arc<ClassMetadata>, Thrown> {
        self.dm()?.get_class_metadata(document.class())
    }

    fn dispatch(&self, name: &str, args: &dyn EventArgs) -> Result<(), Thrown> {
        self.dm()?
            .get_event_manager()
            .dispatch_event(name, Some(args))
            .map_err(event::listener_error)
    }

    fn lifecycle(
        &self,
        class: &ClassMetadata,
        event_name: &str,
        document: &Object,
    ) -> Result<(), Thrown> {
        let args = LifecycleEventArgs::new(document.clone(), self.dm()?);
        class.invoke_lifecycle_callbacks(event_name, document, Some(&args))?;
        if class.read().is_view {
            return Ok(());
        }
        self.dispatch(event_name, &args)
    }

    /// `getDocumentPersister($documentName)`.
    pub fn get_document_persister(&self, document_name: &str) -> Result<DocumentPersister, Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        Ok(DocumentPersister::new(dm, class))
    }

    /// `setParentAssociation($document, $mapping, $parent, $propertyPath)`.
    pub fn set_parent_association(
        &self,
        document: &Object,
        mapping: PhpArray,
        parent: Option<Object>,
        property_path: &str,
    ) {
        let id = oid(document);
        let mut state = self.lock();
        state
            .embedded_documents_registry
            .insert(id, document.clone());
        state.objects.insert(id, document.clone());
        state
            .parent_associations
            .insert(id, (mapping, parent, property_path.to_owned()));
    }

    /// `getParentAssociation($document)`.
    pub fn get_parent_association(&self, document: &Object) -> Option<ParentAssociation> {
        self.lock().parent_associations.get(&oid(document)).cloned()
    }

    /// `commit($options)`: writes every change.
    pub fn commit(&self, options: &PhpArray) -> Result<(), Thrown> {
        let dm = self.dm()?;
        self.dispatch(event::PRE_FLUSH, &ManagerEventArgs::new(dm.clone()))?;
        self.compute_change_sets()?;
        let nothing_to_do = {
            let state = self.lock();
            state.insertions.is_empty()
                && state.upserts.is_empty()
                && state.deletions.is_empty()
                && state.updates.is_empty()
                && state.orphan_removals.is_empty()
        };
        if nothing_to_do {
            return Ok(());
        }
        let in_progress = {
            let mut state = self.lock();
            state.commits_in_progress += 1;
            if state.commits_in_progress > 1 {
                state.commits_in_progress -= 1;
                true
            } else {
                false
            }
        };
        if in_progress {
            return Err(mongodb_exception::commit_in_progress());
        }
        let result = self.do_commit_all(&dm, options);
        self.lock().commits_in_progress -= 1;
        result
    }

    fn do_commit_all(&self, dm: &Arc<DocumentManager>, options: &PhpArray) -> Result<(), Thrown> {
        let orphans = self.lock().orphan_removals.objects();
        for orphan in orphans {
            self.remove(&orphan)?;
        }
        self.dispatch(event::ON_FLUSH, &ManagerEventArgs::new(dm.clone()))?;
        self.do_commit(options)?;
        self.dispatch(event::POST_FLUSH, &ManagerEventArgs::new(dm.clone()))?;
        let collections = mem::take(&mut self.lock().visited_collections);
        for collection in collections {
            if let Some(collection) = collection.downcast_ref::<PersistentCollection>() {
                collection.take_snapshot();
            }
        }
        let mut state = self.lock();
        state.insertions.clear();
        state.upserts.clear();
        state.updates.clear();
        state.deletions.clear();
        state.document_change_sets.clear();
        state.scheduled_for_synchronization.clear();
        state.orphan_removals.clear();
        drop(state);
        Ok(())
    }

    /// `getClassesForCommitAction($documents, $includeEmbedded)`.
    fn classes_for_commit_action(
        &self,
        documents: Vec<Object>,
        include_embedded: bool,
    ) -> Result<Vec<ClassDocuments>, Thrown> {
        let mut divided: Vec<ClassDocuments> = Vec::new();
        let mut embeds: Vec<String> = Vec::new();
        for document in documents {
            let class_name = document.class().to_owned();
            if embeds.contains(&class_name) {
                continue;
            }
            if let Some((_, docs)) = divided.iter_mut().find(|(c, _)| c.name() == class_name) {
                docs.push(document);
                continue;
            }
            let class = self.metadata(&document)?;
            let (embedded, view) = {
                let info = class.read();
                (info.is_embedded_document, info.is_view)
            };
            if embedded && !include_embedded {
                embeds.push(class_name);
                continue;
            }
            if view {
                continue;
            }
            divided.push((class, vec![document]));
        }
        Ok(divided)
    }

    fn do_commit(&self, options: &PhpArray) -> Result<(), Thrown> {
        let upserts = self.lock().upserts.objects();
        for (class, documents) in self.classes_for_commit_action(upserts, false)? {
            self.get_document_persister(class.name())?
                .execute_upserts(&documents, options)?;
            for document in &documents {
                self.post_persist(&class, document)?;
            }
        }
        let insertions = self.lock().insertions.objects();
        for (class, documents) in self.classes_for_commit_action(insertions, false)? {
            self.get_document_persister(class.name())?
                .execute_inserts(&documents, options)?;
            for document in &documents {
                self.post_persist(&class, document)?;
            }
        }
        let updates = self.lock().updates.objects();
        for (class, documents) in self.classes_for_commit_action(updates, false)? {
            self.execute_updates(&class, &documents, options)?;
        }
        let deletions = self.lock().deletions.objects();
        for (class, documents) in self.classes_for_commit_action(deletions, true)? {
            self.execute_deletions(&class, &documents, options)?;
        }
        Ok(())
    }

    /// `LifecycleEventManager::postPersist()`, with `cascadePostPersist()`.
    fn post_persist(&self, class: &ClassMetadata, document: &Object) -> Result<(), Thrown> {
        self.lifecycle(class, event::POST_PERSIST, document)?;
        for entry in embedded_values(class, document)? {
            let entry_class = self.metadata(&entry)?;
            self.post_persist(&entry_class, &entry)?;
        }
        Ok(())
    }

    /// `cascadePostUpdate()`: embedded documents that changed get
    /// `postPersist` (new) or `postUpdate`.
    fn cascade_post_update(&self, class: &ClassMetadata, document: &Object) -> Result<(), Thrown> {
        for entry in embedded_values(class, document)? {
            if self.get_document_change_set(&entry).is_empty() {
                continue;
            }
            let entry_class = self.metadata(&entry)?;
            let event_name = if self.is_scheduled_for_insert(&entry) {
                event::POST_PERSIST
            } else {
                event::POST_UPDATE
            };
            self.lifecycle(&entry_class, event_name, &entry)?;
            self.cascade_post_update(&entry_class, &entry)?;
        }
        Ok(())
    }

    /// `LifecycleEventManager::preUpdate()`, with `cascadePreUpdate()`.
    fn pre_update(&self, class: &ClassMetadata, document: &Object) -> Result<(), Thrown> {
        let dm = self.dm()?;
        if class.has_lifecycle_callbacks(event::PRE_UPDATE) {
            let args = PreUpdateEventArgs::new(
                document.clone(),
                dm.clone(),
                self.get_document_change_set(document),
            );
            class.invoke_lifecycle_callbacks(event::PRE_UPDATE, document, Some(&args))?;
            self.recompute_single_document_change_set(class, document)?;
        }
        if !class.read().is_view {
            let args = PreUpdateEventArgs::new(
                document.clone(),
                dm,
                self.get_document_change_set(document),
            );
            self.dispatch(event::PRE_UPDATE, &args)?;
        }
        for entry in embedded_values(class, document)? {
            if self.is_scheduled_for_insert(&entry)
                || self.get_document_change_set(&entry).is_empty()
            {
                continue;
            }
            let entry_class = self.metadata(&entry)?;
            self.pre_update(&entry_class, &entry)?;
        }
        Ok(())
    }

    fn execute_updates(
        &self,
        class: &Arc<ClassMetadata>,
        documents: &[Object],
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        if class.is_read_only() {
            return Ok(());
        }
        let persister = self.get_document_persister(class.name())?;
        for document in documents {
            self.pre_update(class, document)?;
            if !self.get_document_change_set(document).is_empty() {
                persister.update(document, options)?;
            }
            self.lifecycle(class, event::POST_UPDATE, document)?;
            self.cascade_post_update(class, document)?;
        }
        Ok(())
    }

    fn execute_deletions(
        &self,
        class: &Arc<ClassMetadata>,
        documents: &[Object],
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let embedded = class.is_embedded_document();
        let persister = self.get_document_persister(class.name())?;
        for document in documents {
            if !embedded {
                persister.delete(document, options)?;
            }
            {
                let id = oid(document);
                let mut state = self.lock();
                state.document_identifiers.remove(&id);
                state.original_document_data.remove(&id);
            }
            for (field, mapping) in class.association_mappings() {
                if util::string(&mapping, "type").as_deref() != Some(MANY) {
                    continue;
                }
                let value = class.accessor_value(document, &field)?;
                if let Some(collection) = PersistentCollection::of(&value) {
                    collection.clear_snapshot();
                }
            }
            self.lifecycle(class, event::POST_REMOVE, document)?;
        }
        Ok(())
    }

    /// `getDocumentChangeSet($document)`: field => `[old, new]`.
    pub fn get_document_change_set(&self, document: &Object) -> PhpArray {
        self.lock()
            .document_change_sets
            .get(&oid(document))
            .cloned()
            .unwrap_or_default()
    }

    /// `setDocumentChangeSet($document, $changeset)`.
    pub fn set_document_change_set(&self, document: &Object, change_set: PhpArray) {
        self.lock()
            .document_change_sets
            .insert(oid(document), change_set);
    }

    /// `getDocumentActualData($document)`: the mapped values (`notSaved`
    /// fields left out); `MANY` values that are not persistent collections
    /// yet become ones, in the document too.
    pub fn get_document_actual_data(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let class = self.metadata(document)?;
        let mut actual = PhpArray::new();
        for (name, mapping) in class.field_mappings() {
            if util::is_true(&mapping, "notSaved") {
                continue;
            }
            let value = class.accessor_value(document, &name)?;
            let many = util::isset(&mapping, "association")
                && util::string(&mapping, "type").as_deref() == Some(MANY);
            if many && !value.is_null() && PersistentCollection::of(&value).is_none() {
                let elements = persistent_collection::elements_of(&value)?;
                let collection = PersistentCollection::new(mapping.clone(), elements);
                collection.clear_snapshot();
                collection.set_owner(document, mapping);
                let collection: Object = collection;
                class.set_accessor_value(document, &name, Value::Object(collection.clone()))?;
                actual.insert(name.as_str(), Value::Object(collection));
            } else {
                actual.insert(name.as_str(), value);
            }
        }
        Ok(actual)
    }

    /// `computeChangeSet($class, $document)`: `preFlush` callbacks, then
    /// the change set.
    pub fn compute_change_set(
        &self,
        class: &Arc<ClassMetadata>,
        document: &Object,
    ) -> Result<(), Thrown> {
        let class = if class.read().inheritance_type == class_metadata::INHERITANCE_TYPE_NONE {
            class.clone()
        } else {
            self.metadata(document)?
        };
        if class.has_lifecycle_callbacks(event::PRE_FLUSH) {
            let args = ManagerEventArgs::new(self.dm()?);
            class.invoke_lifecycle_callbacks(event::PRE_FLUSH, document, Some(&args))?;
        }
        self.compute_or_recompute_change_set(&class, document, false)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one method upstream; kept in its order"
    )]
    fn compute_or_recompute_change_set(
        &self,
        class: &Arc<ClassMetadata>,
        document: &Object,
        _recompute: bool,
    ) -> Result<(), Thrown> {
        let info = class.read().clone();
        if info.is_view {
            return Ok(());
        }
        let id = oid(document);
        let actual_data = self.get_document_actual_data(document)?;
        let original = self.lock().original_document_data.get(&id).cloned();
        let is_new_document = original.is_none();
        if let Some(original_data) = original {
            if info.is_read_only {
                return Ok(());
            }
            let mut change_set = PhpArray::new();
            for (prop, actual_value) in actual_data.iter() {
                let prop_name = util::key_string(prop);
                let mapping = info.field_mapping(&prop_name).cloned().unwrap_or_default();
                if util::is_true(&mapping, "notSaved") {
                    continue;
                }
                let org_value = original_data.get(prop).cloned().unwrap_or_default();
                if identical(&org_value, actual_value) {
                    match PersistentCollection::of(actual_value) {
                        Some(collection) if collection.is_dirty() => {}
                        _ => continue,
                    }
                }
                let pair = Value::Array(PhpArray::list([org_value.clone(), actual_value.clone()]));
                let type_name = util::string(&mapping, "type").unwrap_or_default();
                if util::isset(&mapping, "embedded") && type_name == ONE {
                    if let Value::Object(orphan) = &org_value {
                        self.schedule_orphan_removal(orphan);
                    }
                    change_set.insert(prop.clone(), pair);
                    continue;
                }
                if util::isset(&mapping, "reference")
                    && type_name == ONE
                    && util::is_true(&mapping, "isOwningSide")
                {
                    if let Value::Object(orphan) = &org_value
                        && util::is_true(&mapping, "orphanRemoval")
                    {
                        self.schedule_orphan_removal(orphan);
                    }
                    change_set.insert(prop.clone(), pair);
                    continue;
                }
                if util::isset(&mapping, "reference") && util::is_true(&mapping, "isInverseSide") {
                    continue;
                }
                if type_name == MANY {
                    change_set.insert(prop.clone(), pair);
                    continue;
                }
                if type_name == types::DATE {
                    let date = types::get_type(types::DATE)?;
                    let db_org = date.convert_to_database_value(&org_value)?;
                    let db_actual = date.convert_to_database_value(&actual_value.clone())?;
                    if compare::loose_equals(&db_org, &db_actual) {
                        continue;
                    }
                }
                change_set.insert(prop.clone(), pair);
            }
            if !change_set.is_empty() {
                {
                    let mut state = self.lock();
                    let previous = state.document_change_sets.get(&id).cloned();
                    if let Some(previous) = &previous {
                        let keys: Vec<Key> = change_set.keys().cloned().collect();
                        for key in keys {
                            if let Some(Value::Array(old_pair)) = previous.get(&key)
                                && let Some(Value::Array(pair)) = change_set.get_mut(&key)
                            {
                                pair.insert(
                                    0_i64,
                                    old_pair.values().next().cloned().unwrap_or_default(),
                                );
                            }
                        }
                        for (key, value) in previous.iter() {
                            if !change_set.contains_key(key) {
                                change_set.insert(key.clone(), value.clone());
                            }
                        }
                    }
                    state.document_change_sets.insert(id, change_set);
                    state.original_document_data.insert(id, actual_data.clone());
                }
                self.schedule_for_update(document)?;
            }
        } else {
            let mut change_set = PhpArray::new();
            for (prop, actual_value) in actual_data.iter() {
                let prop_name = util::key_string(prop);
                if let Some(collection) = PersistentCollection::of(actual_value)
                    && !collection
                        .get_owner()
                        .is_some_and(|o| util::same(&o, document))
                {
                    let mapping = info.field_mapping(&prop_name).cloned().unwrap_or_default();
                    collection.set_owner(document, mapping);
                }
                let mapping = info.field_mapping(&prop_name).cloned().unwrap_or_default();
                if util::isset(&mapping, "reference") && util::is_true(&mapping, "isInverseSide") {
                    continue;
                }
                change_set.insert(
                    prop.clone(),
                    Value::Array(PhpArray::list([Value::Null, actual_value.clone()])),
                );
            }
            let mut state = self.lock();
            state.original_document_data.insert(id, actual_data.clone());
            state.document_change_sets.insert(id, change_set);
        }

        for (field, mapping) in info.association_mappings {
            if util::not_empty(&mapping, "notSaved") {
                continue;
            }
            let value = class.accessor_value(document, &field)?;
            if value.is_null() {
                continue;
            }
            self.compute_association_changes(document, &mapping, &value)?;
            if util::isset(&mapping, "reference") {
                continue;
            }
            let values: Vec<Object> = if util::string(&mapping, "type").as_deref() == Some(ONE) {
                value.as_object().cloned().into_iter().collect()
            } else {
                persistent_collection::elements_of(&class.accessor_value(document, &field)?)?
                    .values()
                    .filter_map(Value::as_object)
                    .cloned()
                    .collect()
            };
            for entry in values {
                let has_change_set = self.lock().document_change_sets.contains_key(&oid(&entry));
                if !has_change_set {
                    continue;
                }
                {
                    let mut state = self.lock();
                    let change_set = state.document_change_sets.entry(id).or_default();
                    if !util::not_empty(change_set, &field) {
                        let current = actual_data
                            .get(&Key::from(field.as_str()))
                            .cloned()
                            .unwrap_or_else(|| value.clone());
                        change_set.insert(
                            field.as_str(),
                            Value::Array(PhpArray::list([current.clone(), current])),
                        );
                    }
                    drop(state);
                }
                if !is_new_document {
                    self.schedule_for_update(document)?;
                }
                break;
            }
        }
        Ok(())
    }

    /// `computeChangeSets()`: of the documents scheduled for insertion or
    /// upsert, then of every managed document.
    pub fn compute_change_sets(&self) -> Result<(), Thrown> {
        let scheduled: Vec<Object> = {
            let state = self.lock();
            state
                .insertions
                .objects()
                .into_iter()
                .chain(state.upserts.objects())
                .collect()
        };
        for document in scheduled {
            let class = self.metadata(&document)?;
            if class.is_embedded_document() || class.read().is_view {
                continue;
            }
            self.compute_change_set(&class, &document)?;
        }
        let identity_map = self.lock().identity_map.clone();
        for (class_name, documents) in identity_map {
            let class = self.dm()?.get_class_metadata(&class_name)?;
            let (embedded, view, implicit) = {
                let info = class.read();
                (
                    info.is_embedded_document,
                    info.is_view,
                    info.is_change_tracking_deferred_implicit(),
                )
            };
            if embedded || view {
                continue;
            }
            let to_process: Vec<Object> = if implicit {
                documents.into_iter().map(|(_, d)| d).collect()
            } else {
                self.lock()
                    .scheduled_for_synchronization
                    .iter()
                    .find(|(c, _)| *c == class_name)
                    .map_or_default(|(_, s)| s.objects())
            };
            for document in to_process {
                if object_is_lazy(&document) {
                    continue;
                }
                let id = oid(&document);
                let skip = {
                    let state = self.lock();
                    state.insertions.contains(id)
                        || state.upserts.contains(id)
                        || state.deletions.contains(id)
                        || !state.document_states.contains_key(&id)
                };
                if skip {
                    continue;
                }
                self.compute_change_set(&class, &document)?;
            }
        }
        Ok(())
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one method upstream; kept in its order"
    )]
    fn compute_association_changes(
        &self,
        parent_document: &Object,
        assoc: &PhpArray,
        value: &Value,
    ) -> Result<(), Thrown> {
        let is_new_parent = self.lock().insertions.contains(oid(parent_document));
        let class = self.metadata(parent_document)?;
        let embedded = util::isset(assoc, "embedded");
        let strategy = util::string(assoc, "strategy");
        let many = util::string(assoc, "type").as_deref() == Some(MANY);
        if let Some(collection) = PersistentCollection::of(value) {
            if let Value::Object(object) = value {
                let mut state = self.lock();
                if !state
                    .visited_collections
                    .iter()
                    .any(|c| util::same(c, object))
                {
                    state.visited_collections.push(object.clone());
                }
            }
            if collection.is_dirty()
                && (util::is_true(assoc, "isOwningSide") || embedded)
                && (util::not_empty(assoc, "orphanRemoval") || embedded)
            {
                for orphan in collection.get_deleted_documents() {
                    self.schedule_orphan_removal(&orphan);
                }
            }
        }
        let _ = is_new_parent;
        let entries: Vec<(Key, Value)> = if many {
            persistent_collection::elements_of(value)?
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        } else {
            vec![(Key::Int(0), value.clone())]
        };
        let name = util::string(assoc, "name").unwrap_or_default();
        let field_name = util::string(assoc, "fieldName").unwrap_or_default();
        for (count, (key, entry)) in entries.into_iter().enumerate() {
            let Value::Object(mut entry) = entry else {
                return Err(mongodb_exception::invalid_argument(format!(
                    "Expected object, found \"{}\" in {}::{}",
                    util::to_string(&entry).map_or_default(|s| s.to_string_lossy().into_owned()),
                    parent_document.class(),
                    name
                )));
            };
            let target_class = self.metadata(&entry)?;
            let state = self.get_document_state(&entry, Some(STATE_NEW))?;
            let path_key = if strategy.as_deref().is_none_or(class_metadata::is_list) {
                count.to_string()
            } else {
                util::key_string(&key)
            };
            let path = if many {
                format!("{name}.{path_key}")
            } else {
                name.clone()
            };
            match state {
                STATE_NEW => {
                    if !util::is_true(assoc, "isCascadePersist") {
                        return Err(mongodb_exception::invalid_argument(format!(
                            "A new document was found through a relationship that was not configured to cascade persist operations: {}. Explicitly persist the new document or configure cascading persist operations on the relationship.",
                            obj_to_str(&entry)
                        )));
                    }
                    self.persist_new(&target_class, &entry)?;
                    self.set_parent_association(
                        &entry,
                        assoc.clone(),
                        Some(parent_document.clone()),
                        &path,
                    );
                    self.compute_change_set(&target_class, &entry)?;
                }
                STATE_MANAGED => {
                    if target_class.is_embedded_document() {
                        let known_parent =
                            self.get_parent_association(&entry).and_then(|(_, p, _)| p);
                        if let Some(known_parent) = known_parent
                            && !util::same(&known_parent, parent_document)
                        {
                            entry = clone_object(&entry)?;
                            if many {
                                let collection_value =
                                    class.accessor_value(parent_document, &field_name)?;
                                if let Some(collection) =
                                    PersistentCollection::of(&collection_value)
                                {
                                    collection.set(key, Value::Object(entry.clone()));
                                }
                            } else {
                                class.set_field_value(
                                    parent_document,
                                    &field_name,
                                    Value::Object(entry.clone()),
                                )?;
                                let parent_id = oid(parent_document);
                                let mut state = self.lock();
                                if let Some(data) = state.original_document_data.get_mut(&parent_id)
                                {
                                    data.insert(field_name.as_str(), Value::Object(entry.clone()));
                                }
                                if let Some(change_set) =
                                    state.document_change_sets.get_mut(&parent_id)
                                    && let Some(Value::Array(pair)) =
                                        change_set.get_mut(&Key::from(field_name.as_str()))
                                {
                                    pair.insert(1_i64, Value::Object(entry.clone()));
                                }
                            }
                            self.persist_new(&target_class, &entry)?;
                        }
                        self.set_parent_association(
                            &entry,
                            assoc.clone(),
                            Some(parent_document.clone()),
                            &path,
                        );
                        self.compute_change_set(&target_class, &entry)?;
                    }
                }
                STATE_REMOVED => {
                    if many
                        && let Some(collection) = PersistentCollection::of(
                            &class.accessor_value(parent_document, &field_name)?,
                        )
                    {
                        collection.remove(&key);
                    }
                }
                STATE_DETACHED => {
                    return Err(mongodb_exception::invalid_argument(
                        "A detached document was found through a relationship during cascading a persist operation.",
                    ));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// `recomputeSingleDocumentChangeSet($class, $document)`.
    pub fn recompute_single_document_change_set(
        &self,
        class: &ClassMetadata,
        document: &Object,
    ) -> Result<(), Thrown> {
        if object_is_lazy(document) {
            return Ok(());
        }
        let managed = self.lock().document_states.get(&oid(document)) == Some(&STATE_MANAGED);
        if !managed {
            return Err(mongodb_exception::invalid_argument(
                "Document must be managed.",
            ));
        }
        let class = self.dm()?.get_class_metadata(class.name())?;
        self.compute_or_recompute_change_set(&class, document, true)
    }

    fn persist_new(&self, class: &Arc<ClassMetadata>, document: &Object) -> Result<(), Thrown> {
        self.lifecycle(class, event::PRE_PERSIST, document)?;
        let id = oid(document);
        let mut upsert = false;
        let info = class.read().clone();
        if info.identifier.is_some() {
            let mut id_value = class.get_identifier_value(document)?;
            upsert = !info.is_embedded_document && !id_value.is_null();
            if info.generator_type == GENERATOR_TYPE_NONE && id_value.is_null() {
                return Err(mongodb_exception::invalid_argument(format!(
                    "{} uses NONE identifier generation strategy but no identifier was provided when persisting.",
                    document.class()
                )));
            }
            let id_type = util::string(info.get_identifier_mapping()?, "type").unwrap_or_default();
            if id_type == types::ID
                && !id_value.is_null()
                && info.generator_type == GENERATOR_TYPE_AUTO
            {
                let text = util::to_string(&id_value)?;
                let valid = text.len() == 24
                    && text
                        .as_bytes()
                        .iter()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b));
                if !valid {
                    return Err(mongodb_exception::invalid_argument(format!(
                        "{} uses AUTO identifier generation strategy but provided identifier is not a valid ObjectId.",
                        document.class()
                    )));
                }
            }
            if info.generator_type != GENERATOR_TYPE_NONE
                && id_value.is_null()
                && let Some(generator) = &info.id_generator
            {
                let generated = generator.generate(&*self.dm()?, document)?;
                id_value = class
                    .get_php_identifier_value(&class.get_database_identifier_value(&generated)?)?;
                class.set_identifier_value(document, &id_value)?;
            }
            self.lock().document_identifiers.insert(id, id_value);
        } else {
            self.lock()
                .document_identifiers
                .insert(id, Value::Int(i64::try_from(id).unwrap_or_default()));
        }
        {
            let mut state = self.lock();
            state.document_states.insert(id, STATE_MANAGED);
            state.objects.insert(id, document.clone());
        }
        if upsert {
            self.schedule_for_upsert(class, document)
        } else {
            self.schedule_for_insert(class, document)
        }
    }

    /// `scheduleForInsert($class, $document)`.
    pub fn schedule_for_insert(
        &self,
        _class: &ClassMetadata,
        document: &Object,
    ) -> Result<(), Thrown> {
        let id = oid(document);
        let has_identifier = {
            let mut state = self.lock();
            if state.updates.contains(id) {
                return Err(mongodb_exception::invalid_argument(
                    "Dirty document can not be scheduled for insertion.",
                ));
            }
            if state.deletions.contains(id) {
                return Err(mongodb_exception::invalid_argument(
                    "Removed document can not be scheduled for insertion.",
                ));
            }
            if state.insertions.contains(id) {
                return Err(mongodb_exception::invalid_argument(
                    "Document can not be scheduled for insertion twice.",
                ));
            }
            state.insertions.insert(id, document.clone());
            state.objects.insert(id, document.clone());
            state.document_identifiers.contains_key(&id)
        };
        if has_identifier {
            self.add_to_identity_map(document)?;
        }
        Ok(())
    }

    /// `scheduleForUpsert($class, $document)`.
    pub fn schedule_for_upsert(
        &self,
        class: &ClassMetadata,
        document: &Object,
    ) -> Result<(), Thrown> {
        let id = oid(document);
        if class.is_embedded_document() {
            return Err(mongodb_exception::invalid_argument(
                "Embedded document can not be scheduled for upsert.",
            ));
        }
        {
            let state = self.lock();
            if state.updates.contains(id) {
                return Err(mongodb_exception::invalid_argument(
                    "Dirty document can not be scheduled for upsert.",
                ));
            }
            if state.deletions.contains(id) {
                return Err(mongodb_exception::invalid_argument(
                    "Removed document can not be scheduled for upsert.",
                ));
            }
            if state.upserts.contains(id) {
                return Err(mongodb_exception::invalid_argument(
                    "Document can not be scheduled for upsert twice.",
                ));
            }
        }
        let identifier = class.get_identifier_value(document)?;
        {
            let mut state = self.lock();
            state.upserts.insert(id, document.clone());
            state.objects.insert(id, document.clone());
            state.document_identifiers.insert(id, identifier);
        }
        self.add_to_identity_map(document)?;
        Ok(())
    }

    /// `isScheduledForInsert($document)`.
    pub fn is_scheduled_for_insert(&self, document: &Object) -> bool {
        self.lock().insertions.contains(oid(document))
    }

    /// `isScheduledForUpsert($document)`.
    pub fn is_scheduled_for_upsert(&self, document: &Object) -> bool {
        self.lock().upserts.contains(oid(document))
    }

    /// `scheduleForUpdate($document)`.
    pub fn schedule_for_update(&self, document: &Object) -> Result<(), Thrown> {
        let id = oid(document);
        let mut state = self.lock();
        if !state.document_identifiers.contains_key(&id) {
            return Err(mongodb_exception::invalid_argument(
                "Document has no identity.",
            ));
        }
        if state.deletions.contains(id) {
            return Err(mongodb_exception::invalid_argument("Document is removed."));
        }
        if state.updates.contains(id) || state.insertions.contains(id) || state.upserts.contains(id)
        {
            return Ok(());
        }
        state.updates.insert(id, document.clone());
        drop(state);
        Ok(())
    }

    /// `isScheduledForUpdate($document)`.
    pub fn is_scheduled_for_update(&self, document: &Object) -> bool {
        self.lock().updates.contains(oid(document))
    }

    /// `isScheduledForSynchronization($document)`.
    pub fn is_scheduled_for_synchronization(&self, document: &Object) -> Result<bool, Thrown> {
        let class = self.metadata(document)?;
        Ok(self
            .lock()
            .scheduled_for_synchronization
            .iter()
            .any(|(c, s)| c == class.name() && s.contains(oid(document))))
    }

    /// `scheduleForSynchronization($document)`.
    pub fn schedule_for_synchronization(&self, document: &Object) -> Result<(), Thrown> {
        let class = self.metadata(document)?;
        let mut state = self.lock();
        let position = state
            .scheduled_for_synchronization
            .iter()
            .position(|(c, _)| c == class.name());
        let index = position.unwrap_or_else(|| {
            state
                .scheduled_for_synchronization
                .push((class.name().to_owned(), Scheduled::default()));
            state.scheduled_for_synchronization.len() - 1
        });
        state.scheduled_for_synchronization[index]
            .1
            .insert(oid(document), document.clone());
        drop(state);
        Ok(())
    }

    /// `scheduleForDelete($document, $isView)`.
    pub fn schedule_for_delete(&self, document: &Object, is_view: bool) -> Result<(), Thrown> {
        let id = oid(document);
        if self.lock().insertions.contains(id) {
            if self.is_in_identity_map(document)? {
                self.remove_from_identity_map(document)?;
            }
            let mut state = self.lock();
            state.insertions.remove(id);
            state.document_states.remove(&id);
            state.document_identifiers.remove(&id);
            drop(state);
            return Ok(());
        }
        if !self.is_in_identity_map(document)? {
            return Ok(());
        }
        self.remove_from_identity_map(document)?;
        let mut state = self.lock();
        state.document_states.insert(id, STATE_REMOVED);
        state.updates.remove(id);
        state.upserts.remove(id);
        if !state.deletions.contains(id) && !is_view {
            state.deletions.insert(id, document.clone());
        }
        drop(state);
        Ok(())
    }

    /// `isScheduledForDelete($document)`.
    pub fn is_scheduled_for_delete(&self, document: &Object) -> bool {
        self.lock().deletions.contains(oid(document))
    }

    /// `isDocumentScheduled($document)`.
    pub fn is_document_scheduled(&self, document: &Object) -> bool {
        let id = oid(document);
        let state = self.lock();
        state.insertions.contains(id)
            || state.upserts.contains(id)
            || state.updates.contains(id)
            || state.deletions.contains(id)
    }

    fn id_for_identity_map(
        &self,
        class: &ClassMetadata,
        document: &Object,
    ) -> Result<String, Thrown> {
        if class.identifier().is_none() {
            return Ok(oid(document).to_string());
        }
        let id = self
            .lock()
            .document_identifiers
            .get(&oid(document))
            .cloned()
            .unwrap_or_default();
        Ok(serialize_id(&class.get_database_identifier_value(&id)?))
    }

    /// `addToIdentityMap($document)`: `false` when a document with the
    /// same identifier is there already.
    pub fn add_to_identity_map(&self, document: &Object) -> Result<bool, Thrown> {
        let class = self.metadata(document)?;
        let id = self.id_for_identity_map(&class, document)?;
        let mut state = self.lock();
        if state.identity_get(class.name(), &id).is_some() {
            return Ok(false);
        }
        state
            .identity_slot(class.name())
            .push((id, document.clone()));
        state.objects.insert(oid(document), document.clone());
        drop(state);
        Ok(true)
    }

    /// `getDocumentState($document, $assume)`.
    pub fn get_document_state(
        &self,
        document: &Object,
        assume: Option<i64>,
    ) -> Result<i64, Thrown> {
        if let Some(state) = self.lock().document_states.get(&oid(document)) {
            return Ok(*state);
        }
        let class = self.metadata(document)?;
        if class.is_embedded_document() {
            return Ok(STATE_NEW);
        }
        if let Some(assume) = assume {
            return Ok(assume);
        }
        let id = class.get_identifier_object(document)?;
        if id.is_null() {
            return Ok(STATE_NEW);
        }
        if self.try_get_by_id(&id, &class)?.is_some() {
            return Ok(STATE_DETACHED);
        }
        if self
            .get_document_persister(class.name())?
            .exists(document)?
        {
            return Ok(STATE_DETACHED);
        }
        Ok(STATE_NEW)
    }

    /// `removeFromIdentityMap($document)`.
    pub fn remove_from_identity_map(&self, document: &Object) -> Result<bool, Thrown> {
        let id = oid(document);
        if !self.lock().document_identifiers.contains_key(&id) {
            return Ok(false);
        }
        let class = self.metadata(document)?;
        let key = self.id_for_identity_map(&class, document)?;
        let mut state = self.lock();
        let slot = state.identity_slot(class.name());
        let before = slot.len();
        slot.retain(|(k, _)| *k != key);
        let removed = slot.len() != before;
        if removed {
            state.document_states.insert(id, STATE_DETACHED);
        }
        drop(state);
        Ok(removed)
    }

    /// `getById($id, $class)`.
    pub fn get_by_id(&self, id: &Value, class: &ClassMetadata) -> Result<Object, Thrown> {
        self.try_get_by_id(id, class)?.ok_or_else(|| {
            Thrown::new(
                "Warning",
                format!("Undefined array key \"{}\"", serialize_id(id)),
                0,
            )
        })
    }

    /// `tryGetById($id, $class)`.
    pub fn try_get_by_id(
        &self,
        id: &Value,
        class: &ClassMetadata,
    ) -> Result<Option<Object>, Thrown> {
        if class.identifier().is_none() {
            return Err(mongodb_exception::invalid_argument(format!(
                "Class \"{}\" does not have an identifier",
                class.name()
            )));
        }
        let key = serialize_id(&class.get_database_identifier_value(id)?);
        Ok(self.lock().identity_get(class.name(), &key))
    }

    /// `isInIdentityMap($document)`.
    pub fn is_in_identity_map(&self, document: &Object) -> Result<bool, Thrown> {
        if !self
            .lock()
            .document_identifiers
            .contains_key(&oid(document))
        {
            return Ok(false);
        }
        let class = self.metadata(document)?;
        let id = self.id_for_identity_map(&class, document)?;
        Ok(self.lock().identity_get(class.name(), &id).is_some())
    }

    /// `containsId($id, $rootClassName)`.
    pub fn contains_id(&self, id: &Value, root_class_name: &str) -> bool {
        self.lock()
            .identity_get(root_class_name, &serialize_id(id))
            .is_some()
    }

    /// `persist($document)`.
    pub fn persist(&self, document: &Object) -> Result<(), Thrown> {
        let class = self.metadata(document)?;
        {
            let info = class.read();
            if info.is_mapped_superclass || info.is_query_result_document {
                return Err(mongodb_exception::cannot_persist_mapped_superclass(
                    class.name(),
                ));
            }
        }
        let mut visited = Vec::new();
        self.do_persist(document, &mut visited)
    }

    fn do_persist(&self, document: &Object, visited: &mut Vec<Object>) -> Result<(), Thrown> {
        if visited.iter().any(|v| util::same(v, document)) {
            return Ok(());
        }
        visited.push(document.clone());
        let class = self.metadata(document)?;
        match self.get_document_state(document, Some(STATE_NEW))? {
            STATE_MANAGED => {
                let (explicit, view) = {
                    let info = class.read();
                    (info.is_change_tracking_deferred_explicit(), info.is_view)
                };
                if explicit && !view {
                    self.schedule_for_synchronization(document)?;
                }
            }
            STATE_NEW => {
                if class.read().is_view {
                    return Ok(());
                }
                self.persist_new(&class, document)?;
            }
            STATE_REMOVED => {
                self.lock().deletions.remove(oid(document));
                self.persist_new(&class, document)?;
            }
            STATE_DETACHED => {
                return Err(mongodb_exception::invalid_argument(
                    "Behavior of persist() for a detached document is not yet defined.",
                ));
            }
            other => return Err(mongodb_exception::invalid_document_state(other)),
        }
        self.cascade_persist(&class, document, visited)
    }

    fn cascade_persist(
        &self,
        class: &ClassMetadata,
        document: &Object,
        visited: &mut Vec<Object>,
    ) -> Result<(), Thrown> {
        for (field, mapping) in class.association_mappings() {
            if !util::is_true(&mapping, "isCascadePersist") {
                continue;
            }
            let related = class.accessor_value(document, &field)?;
            let embedded = util::not_empty(&mapping, "embedded");
            match &related {
                Value::Null => {}
                Value::Object(object)
                    if PersistentCollection::of(&related).is_none()
                        && !object.instance_of("Doctrine\\Common\\Collections\\Collection") =>
                {
                    let mut object = object.clone();
                    if embedded {
                        let known_parent =
                            self.get_parent_association(&object).and_then(|(_, p, _)| p);
                        if let Some(known_parent) = known_parent
                            && !util::same(&known_parent, document)
                        {
                            object = clone_object(&object)?;
                            class.set_field_value(
                                document,
                                &field,
                                Value::Object(object.clone()),
                            )?;
                        }
                        self.set_parent_association(
                            &object,
                            mapping,
                            Some(document.clone()),
                            &field,
                        );
                    }
                    self.do_persist(&object, visited)?;
                }
                _ => {
                    if let Some(collection) = PersistentCollection::of(&related)
                        && !collection
                            .get_owner()
                            .is_some_and(|o| util::same(&o, document))
                    {
                        collection.set_owner(document, mapping.clone());
                    }
                    let strategy = util::string(&mapping, "strategy").unwrap_or_default();
                    let elements = persistent_collection::elements_of(&related)?;
                    for (count, (key, value)) in elements.iter().enumerate() {
                        let Value::Object(mut object) = value.clone() else {
                            continue;
                        };
                        if embedded {
                            let known_parent =
                                self.get_parent_association(&object).and_then(|(_, p, _)| p);
                            if let Some(known_parent) = known_parent
                                && !util::same(&known_parent, document)
                            {
                                object = clone_object(&object)?;
                                if let Some(collection) = PersistentCollection::of(&related) {
                                    collection.set(key.clone(), Value::Object(object.clone()));
                                }
                            }
                            let path_key = if class_metadata::is_list(&strategy) {
                                count.to_string()
                            } else {
                                util::key_string(key)
                            };
                            self.set_parent_association(
                                &object,
                                mapping.clone(),
                                Some(document.clone()),
                                &format!("{field}.{path_key}"),
                            );
                        }
                        self.do_persist(&object, visited)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// `remove($document)`.
    pub fn remove(&self, document: &Object) -> Result<(), Thrown> {
        let mut visited = Vec::new();
        self.do_remove(document, &mut visited)
    }

    fn do_remove(&self, document: &Object, visited: &mut Vec<Object>) -> Result<(), Thrown> {
        if visited.iter().any(|v| util::same(v, document)) {
            return Ok(());
        }
        visited.push(document.clone());
        let class = self.metadata(document)?;
        for (field, mapping) in class.field_mappings() {
            if !util::is_true(&mapping, "isCascadeRemove")
                && !util::is_true(&mapping, "orphanRemoval")
            {
                continue;
            }
            let related = class.get_field_value(document, &field)?;
            for object in related_objects(&related)? {
                self.do_remove(&object, visited)?;
            }
        }
        match self.get_document_state(document, None)? {
            STATE_NEW | STATE_REMOVED => {}
            STATE_MANAGED => {
                self.lifecycle(&class, event::PRE_REMOVE, document)?;
                let view = class.read().is_view;
                self.schedule_for_delete(document, view)?;
            }
            STATE_DETACHED => return Err(mongodb_exception::detached_document_cannot_be_removed()),
            other => return Err(mongodb_exception::invalid_document_state(other)),
        }
        Ok(())
    }

    /// `detach($document)`.
    pub fn detach(&self, document: &Object) -> Result<(), Thrown> {
        let mut visited = Vec::new();
        self.do_detach(document, &mut visited)
    }

    fn do_detach(&self, document: &Object, visited: &mut Vec<Object>) -> Result<(), Thrown> {
        if visited.iter().any(|v| util::same(v, document)) {
            return Ok(());
        }
        visited.push(document.clone());
        match self.get_document_state(document, Some(STATE_DETACHED))? {
            STATE_MANAGED => {
                self.remove_from_identity_map(document)?;
                let id = oid(document);
                let mut state = self.lock();
                state.insertions.remove(id);
                state.updates.remove(id);
                state.deletions.remove(id);
                state.upserts.remove(id);
                state.document_identifiers.remove(&id);
                state.document_states.remove(&id);
                state.original_document_data.remove(&id);
                state.parent_associations.remove(&id);
                state.embedded_documents_registry.remove(&id);
                state.document_change_sets.remove(&id);
                state.objects.remove(&id);
            }
            _ => return Ok(()),
        }
        let class = self.metadata(document)?;
        for (field, mapping) in class.field_mappings() {
            if !util::is_true(&mapping, "isCascadeDetach") {
                continue;
            }
            let related = class.accessor_value(document, &field)?;
            for object in related_objects(&related)? {
                self.do_detach(&object, visited)?;
            }
        }
        Ok(())
    }

    /// `refresh($document)`.
    pub fn refresh(&self, document: &Object) -> Result<(), Thrown> {
        let mut visited = Vec::new();
        self.do_refresh(document, &mut visited)
    }

    fn do_refresh(&self, document: &Object, visited: &mut Vec<Object>) -> Result<(), Thrown> {
        if visited.iter().any(|v| util::same(v, document)) {
            return Ok(());
        }
        visited.push(document.clone());
        let class = self.metadata(document)?;
        if !class.is_embedded_document() {
            if self.get_document_state(document, None)? != STATE_MANAGED {
                return Err(mongodb_exception::invalid_argument(
                    "Document is not MANAGED.",
                ));
            }
            self.get_document_persister(class.name())?
                .refresh(document)?;
        }
        for (field, mapping) in class.association_mappings() {
            if !util::is_true(&mapping, "isCascadeRefresh") {
                continue;
            }
            let related = class.accessor_value(document, &field)?;
            for object in related_objects(&related)? {
                self.do_refresh(&object, visited)?;
            }
        }
        Ok(())
    }

    /// `clear($documentName)`: forgets every document (or those of one
    /// class), then `onClear`.
    pub fn clear(&self, document_name: Option<&str>) -> Result<(), Thrown> {
        let dm = self.dm()?;
        match document_name {
            None => {
                let mut state = self.lock();
                let commits_in_progress = state.commits_in_progress;
                *state = State::default();
                state.commits_in_progress = commits_in_progress;
            }
            Some(name) => {
                let documents: Vec<Object> = self
                    .lock()
                    .identity_map
                    .iter()
                    .filter(|(c, _)| c == name)
                    .flat_map(|(_, docs)| docs.iter().map(|(_, d)| d.clone()))
                    .collect();
                let mut visited = Vec::new();
                for document in documents {
                    self.do_detach(&document, &mut visited)?;
                }
            }
        }
        let args = OnClearEventArgs::new(dm, document_name.map(str::to_owned));
        self.dispatch(event::ON_CLEAR, &args)
    }

    /// `scheduleOrphanRemoval($document)`.
    pub fn schedule_orphan_removal(&self, document: &Object) {
        let id = oid(document);
        let mut state = self.lock();
        state.orphan_removals.insert(id, document.clone());
        state.objects.insert(id, document.clone());
    }

    /// `unscheduleOrphanRemoval($document)`.
    pub fn unschedule_orphan_removal(&self, document: &Object) {
        self.lock().orphan_removals.remove(oid(document));
    }

    /// `getOwningDocument($document)`: the top-level document an embedded
    /// document belongs to.
    pub fn get_owning_document(&self, document: &Object) -> Result<Object, Thrown> {
        let mut document = document.clone();
        let mut class = self.metadata(&document)?;
        while class.is_embedded_document() {
            let parent = self
                .get_parent_association(&document)
                .and_then(|(_, p, _)| p)
                .ok_or_else(|| {
                    Thrown::new(
                        "UnexpectedValueException",
                        format!(
                            "Could not determine parent association for {}",
                            document.class()
                        ),
                        0,
                    )
                })?;
            document = parent;
            class = self.metadata(&document)?;
        }
        Ok(document)
    }

    /// `getOrCreateDocument($className, $data, $hints, $document)`: the
    /// managed document with this data's identifier, or a new one
    /// hydrated from it.
    pub fn get_or_create_document(
        &self,
        class_name: &str,
        data: &PhpArray,
        hints: Hints,
        document: Option<Object>,
    ) -> Result<Object, Thrown> {
        let dm = self.dm()?;
        let mut class = dm.get_class_metadata(class_name)?;
        let mut data = data.clone();
        let (discriminator_field, default_value, map) = {
            let info = class.read();
            (
                info.discriminator_field.clone(),
                info.default_discriminator_value.clone(),
                info.discriminator_map.clone(),
            )
        };
        let mut discriminator_value = None;
        if let Some(field) = &discriminator_field
            && util::isset(&data, field)
        {
            discriminator_value = Some(util::get(&data, field));
        } else if let Some(default) = default_value {
            discriminator_value = Some(Value::from(default));
        }
        if let Some(value) = discriminator_value {
            let key = Key::from(util::to_string(&value)?);
            let target = map.get(&key).cloned().unwrap_or(value);
            class = dm.get_class_metadata(&util::to_string(&target)?.to_string_lossy())?;
            let field = class.read().discriminator_field.clone();
            if let Some(field) = field {
                data.remove(&Key::from(field.as_str()));
            }
        }

        if hints.read_only {
            let document = class.new_instance()?;
            hydrator::hydrate(&dm, &document, &data, hints)?;
            return Ok(document);
        }

        let query_result = class.read().is_query_result_document;
        let (id, serialized_id, managed) = if query_result {
            (Value::Null, String::new(), None)
        } else {
            let id = class.get_database_identifier_value(&util::get(&data, "_id"))?;
            let serialized_id = serialize_id(&id);
            let managed = self.lock().identity_get(class.name(), &serialized_id);
            (id, serialized_id, managed)
        };
        if let Some(document) = managed {
            let lazy = object_is_lazy(&document);
            if lazy && let Some(ghost) = DocumentObject::of(&*document) {
                // Before the preLoad event, which sees an initialized document.
                ghost.mark_lazy_object_as_initialized();
            }
            if lazy || hints.refresh {
                let hydrated = hydrator::hydrate(&dm, &document, &data, hints)?;
                self.lock()
                    .original_document_data
                    .insert(oid(&document), hydrated);
            }
            return Ok(document);
        }
        let document = match document {
            Some(document) => document,
            None => class.new_instance()?,
        };
        if !query_result {
            self.register_managed(&document, &id, data.clone())?;
            let mut state = self.lock();
            state.document_states.insert(oid(&document), STATE_MANAGED);
            if state.identity_get(class.name(), &serialized_id).is_none() {
                state
                    .identity_slot(class.name())
                    .push((serialized_id, document.clone()));
            }
        }
        let hydrated = hydrator::hydrate(&dm, &document, &data, hints)?;
        if !query_result && !class.read().is_view {
            self.lock()
                .original_document_data
                .insert(oid(&document), hydrated);
        }
        Ok(document)
    }

    /// `getIdentityMap()`: class => documents.
    pub fn get_identity_map(&self) -> Vec<(String, Vec<Object>)> {
        self.lock()
            .identity_map
            .iter()
            .map(|(c, docs)| (c.clone(), docs.iter().map(|(_, d)| d.clone()).collect()))
            .collect()
    }

    /// `getOriginalDocumentData($document)`.
    pub fn get_original_document_data(&self, document: &Object) -> PhpArray {
        self.lock()
            .original_document_data
            .get(&oid(document))
            .cloned()
            .unwrap_or_default()
    }

    /// `setOriginalDocumentData($document, $data)`.
    pub fn set_original_document_data(&self, document: &Object, data: PhpArray) {
        let id = oid(document);
        let mut state = self.lock();
        state.original_document_data.insert(id, data);
        state.document_change_sets.remove(&id);
        state.objects.insert(id, document.clone());
    }

    /// `setOriginalDocumentProperty($oid, $property, $value)`.
    pub fn set_original_document_property(&self, document: &Object, property: &str, value: Value) {
        self.lock()
            .original_document_data
            .entry(oid(document))
            .or_default()
            .insert(property, value);
    }

    /// `getDocumentIdentifier($document)`.
    pub fn get_document_identifier(&self, document: &Object) -> Value {
        self.lock()
            .document_identifiers
            .get(&oid(document))
            .cloned()
            .unwrap_or_default()
    }

    /// `hasPendingInsertions()`.
    pub fn has_pending_insertions(&self) -> bool {
        !self.lock().insertions.is_empty()
    }

    /// `size()`: the documents in the identity map.
    pub fn size(&self) -> usize {
        self.lock().identity_map.iter().map(|(_, d)| d.len()).sum()
    }

    /// `registerManaged($document, $id, $data)`.
    pub fn register_managed(
        &self,
        document: &Object,
        id: &Value,
        data: PhpArray,
    ) -> Result<(), Thrown> {
        let document_oid = oid(document);
        let class = self.metadata(document)?;
        let identifier = if class.identifier().is_none() || id.is_null() {
            Value::Int(i64::try_from(document_oid).unwrap_or_default())
        } else {
            class.get_php_identifier_value(id)?
        };
        {
            let mut state = self.lock();
            state.document_identifiers.insert(document_oid, identifier);
            state.document_states.insert(document_oid, STATE_MANAGED);
            state.original_document_data.insert(document_oid, data);
            state.objects.insert(document_oid, document.clone());
        }
        self.add_to_identity_map(document)?;
        Ok(())
    }

    /// `clearDocumentChangeSet($oid)`.
    pub fn clear_document_change_set(&self, document: &Object) {
        self.lock()
            .document_change_sets
            .insert(oid(document), PhpArray::new());
    }

    /// `getScheduledDocumentInsertions()`.
    pub fn get_scheduled_document_insertions(&self) -> Vec<Object> {
        self.lock().insertions.objects()
    }

    /// `getScheduledDocumentUpserts()`.
    pub fn get_scheduled_document_upserts(&self) -> Vec<Object> {
        self.lock().upserts.objects()
    }

    /// `getScheduledDocumentUpdates()`.
    pub fn get_scheduled_document_updates(&self) -> Vec<Object> {
        self.lock().updates.objects()
    }

    /// `getScheduledDocumentDeletions()`.
    pub fn get_scheduled_document_deletions(&self) -> Vec<Object> {
        self.lock().deletions.objects()
    }

    /// `hasScheduledCollections($document)`: collections are written with
    /// their owner's change set here, so never.
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub const fn has_scheduled_collections(&self, _document: &Object) -> bool {
        false
    }

    /// `initializeObject($obj)`: runs the initializer of a lazy document.
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn initialize_object(&self, object: &Object) -> Result<(), Thrown> {
        DocumentObject::of(&**object).map_or(Ok(()), DocumentObject::initialize)
    }

    /// `isUninitializedObject($obj)`: whether it is a document that is still
    /// lazy (a persistent collection never is).
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn is_uninitialized_object(&self, object: &Value) -> bool {
        object.as_object().is_some_and(object_is_lazy)
    }
}

fn object_is_lazy(object: &Object) -> bool {
    DocumentObject::of(&**object).is_some_and(DocumentObject::is_uninitialized_lazy_object)
}

/// The embedded documents a document holds, one or many per field.
fn embedded_values(class: &ClassMetadata, document: &Object) -> Result<Vec<Object>, Thrown> {
    let mut values = Vec::new();
    for (field, mapping) in class.association_mappings() {
        if !util::isset(&mapping, "embedded") {
            continue;
        }
        let value = class.accessor_value(document, &field)?;
        if value.is_null() {
            continue;
        }
        if util::string(&mapping, "type").as_deref() == Some(ONE) {
            if let Value::Object(object) = value {
                values.push(object);
            }
        } else {
            values.extend(
                persistent_collection::elements_of(&value)?
                    .values()
                    .filter_map(Value::as_object)
                    .cloned(),
            );
        }
    }
    Ok(values)
}

/// `$a === $b`.
fn identical(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => util::same(a, b),
        _ => a.identical(b),
    }
}

/// The documents a field holds: one, or a collection's.
fn related_objects(value: &Value) -> Result<Vec<Object>, Thrown> {
    Ok(match value {
        Value::Null => Vec::new(),
        Value::Object(object)
            if PersistentCollection::of(value).is_none()
                && !object.instance_of("Doctrine\\Common\\Collections\\Collection") =>
        {
            vec![object.clone()]
        }
        other => persistent_collection::elements_of(other)?
            .values()
            .filter_map(Value::as_object)
            .cloned()
            .collect(),
    })
}

/// `clone $object`: a shallow copy, on which the class's `__clone()` body
/// runs when one is registered ([`object::register_method`]).
fn clone_object(object: &Object) -> Result<Object, Thrown> {
    let copy = match DocumentObject::of(&**object) {
        Some(document) => document.copy()?,
        None => copy_properties(object)?,
    };
    if let Some(body) = object::find_method(copy.class(), "__clone") {
        body(&copy, Call::default())?;
    }
    Ok(copy)
}

/// A new instance of the class with the same property values.
fn copy_properties(object: &Object) -> Result<Object, Thrown> {
    let copy = ReflectionClass::new(object.class())?.new_instance_without_constructor()?;
    let mut class = php_reflection::class_info(object.class());
    let mut depth = 0;
    while let Some(info) = class {
        for property in info.properties() {
            let property = ReflectionProperty::new(info.name(), property.name())?;
            if let Some(Ok(value)) = property.read_raw(&**object) {
                property.set_value(&*copy, value)?;
            }
        }
        depth += 1;
        class = info
            .parent()
            .filter(|_| depth < 64)
            .and_then(php_reflection::class_info);
    }
    Ok(copy)
}

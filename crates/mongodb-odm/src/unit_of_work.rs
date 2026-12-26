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
//! Upstream: doctrine/mongodb-odm src/UnitOfWork.php

#![expect(
    clippy::disallowed_types,
    reason = "documents are PHP objects (shared handles) and metadata is shared with the factory"
)]

mod merge;

use std::collections::HashMap;
use std::fmt::{self, Write as _};
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value, compare};
use php2rs_doctrine_collections::object::ArrayCollectionObject;
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::{Session, has_error_label};

use crate::document_manager::DocumentManager;
use crate::event::{self, ManagerEventArgs, OnClearEventArgs};
use crate::lifecycle_event_manager::LifecycleEventManager;
use crate::mapping::class_metadata::{
    self, ClassMetadata, GENERATOR_TYPE_AUTO, GENERATOR_TYPE_NONE, MANY, ONE,
};
use crate::object::{self, Call, DocumentObject};
use crate::persistent_collection::{self, PersistentCollection, exception};
use crate::persisters::collection_persister::CollectionPersister;
use crate::persisters::document_persister::DocumentPersister;
use crate::persisters::persistence_builder::PersistenceBuilder;
use crate::poison::IgnorePoison;
use crate::{deprecation, hydrator, lock_mode, mongodb_exception, types, util};

const NOTIFY_PROPERTY_CHANGED: &str = "Doctrine\\Persistence\\NotifyPropertyChanged";
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";

/// `UnitOfWork::TRANSACTION_OPTIONS`.
const TRANSACTION_OPTIONS: [&str; 4] = [
    "maxCommitTimeMS",
    "readConcern",
    "readPreference",
    "writeConcern",
];

/// `UnitOfWork::STATE_MANAGED`.
pub const STATE_MANAGED: i64 = 1;
/// `UnitOfWork::STATE_NEW`.
pub const STATE_NEW: i64 = 2;
/// `UnitOfWork::STATE_DETACHED`.
pub const STATE_DETACHED: i64 = 3;
/// `UnitOfWork::STATE_REMOVED`.
pub const STATE_REMOVED: i64 = 4;

/// The query hints the unit of work reads (`Query::HINT_REFRESH`,
/// `Query::HINT_READ_ONLY`, `Query::HINT_READ_PREFERENCE`).
#[derive(Debug, Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's query hints, independent flags"
)]
pub struct Hints {
    /// `Query::HINT_REFRESH`: overwrite managed documents with the data.
    pub refresh: bool,
    /// `Query::HINT_READ_ONLY`: new, unmanaged documents.
    pub read_only: bool,
    /// `Query::HINT_READ_PREFERENCE`: for the queries of the collections.
    pub read_preference: Option<Object>,
}

impl Hints {
    /// The array of PHP, keyed by the `Query::HINT_*` constants.
    pub fn to_array(&self) -> PhpArray {
        let mut array = PhpArray::new();
        if self.refresh {
            array.insert(1_i64, Value::Bool(true));
        }
        if let Some(read_preference) = &self.read_preference {
            array.insert(3_i64, Value::Object(read_preference.clone()));
        }
        if self.read_only {
            array.insert(5_i64, Value::Bool(true));
        }
        array
    }

    /// The hints of such an array.
    pub fn from_array(array: &PhpArray) -> Self {
        let hint = |key: i64| array.get(&Key::Int(key));
        Self {
            refresh: hint(1).is_some_and(Value::is_truthy),
            read_only: hint(5).is_some_and(Value::is_truthy),
            read_preference: hint(3).and_then(Value::as_object).cloned(),
        }
    }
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
    collection_deletions: Scheduled,
    collection_updates: Scheduled,
    /// `$hasScheduledCollections`: owning document => collections.
    has_scheduled_collections: HashMap<Oid, Scheduled>,
    /// `$visitedCollections`: owning document => collections, in order.
    visited_collections: Vec<(Oid, Vec<Object>)>,
    persisters: HashMap<String, Arc<DocumentPersister>>,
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
    lifecycle: LifecycleEventManager,
}

impl fmt::Debug for UnitOfWork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.lock();
        let commits_in_progress = state.commits_in_progress;
        let parent_associations = state.parent_associations.len();
        let embedded_documents = state.embedded_documents_registry.len();
        drop(state);
        f.debug_struct("UnitOfWork")
            .field("size", &self.size())
            .field("commits_in_progress", &commits_in_progress)
            .field("parent_associations", &parent_associations)
            .field("embedded_documents_registry", &embedded_documents)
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
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\UnitOfWork";

    /// `new UnitOfWork($dm, $evm, $hydratorFactory)`.
    pub fn new(dm: Weak<DocumentManager>) -> Self {
        Self {
            lifecycle: LifecycleEventManager::new(dm.clone()),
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

    /// `getDocumentPersister($documentName)`.
    ///
    /// # Errors
    ///
    /// For a class without metadata.
    pub fn get_document_persister(
        &self,
        document_name: &str,
    ) -> Result<Arc<DocumentPersister>, Thrown> {
        if let Some(persister) = self.lock().persisters.get(document_name) {
            return Ok(persister.clone());
        }
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        let persister = Arc::new(DocumentPersister::new(&dm, class));
        self.lock()
            .persisters
            .insert(document_name.to_owned(), persister.clone());
        Ok(persister)
    }

    /// `setDocumentPersister($documentName, $persister)`.
    pub fn set_document_persister(&self, document_name: &str, persister: Arc<DocumentPersister>) {
        self.lock()
            .persisters
            .insert(document_name.to_owned(), persister);
    }

    /// `getPersistenceBuilder()`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` when the document manager is gone.
    pub fn get_persistence_builder(&self) -> Result<PersistenceBuilder, Thrown> {
        Ok(PersistenceBuilder::new(&self.dm()?))
    }

    /// `getCollectionPersister()`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` when the document manager is gone.
    pub fn get_collection_persister(&self) -> Result<CollectionPersister, Thrown> {
        Ok(CollectionPersister::new(&self.dm()?))
    }

    /// The manager of the lifecycle events.
    pub const fn get_lifecycle_event_manager(&self) -> &LifecycleEventManager {
        &self.lifecycle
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
        for option in deprecation::WRITE_OPTIONS {
            if options.get(&Key::from(option)).is_some() {
                deprecation::trigger(
                    "2.6",
                    &format!("The \"{option}\" commit option is deprecated."),
                )?;
            }
        }
        let dm = self.dm()?;
        self.dispatch(event::PRE_FLUSH, &ManagerEventArgs::new(dm.clone()))?;
        self.compute_change_sets()?;
        let nothing_to_do = {
            let state = self.lock();
            state.insertions.is_empty()
                && state.upserts.is_empty()
                && state.deletions.is_empty()
                && state.updates.is_empty()
                && state.collection_updates.is_empty()
                && state.collection_deletions.is_empty()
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
        self.lifecycle.clear_transactional_state();
        result
    }

    fn do_commit_all(&self, dm: &Arc<DocumentManager>, options: &PhpArray) -> Result<(), Thrown> {
        let orphans = self.lock().orphan_removals.objects();
        for orphan in orphans {
            self.remove(&orphan)?;
        }
        self.dispatch(event::ON_FLUSH, &ManagerEventArgs::new(dm.clone()))?;
        if self.use_transaction(dm, options) {
            let session = dm.get_client().start_session(&PhpArray::new())?;
            let object: Object = Arc::new(session.clone());
            self.lifecycle.enable_transactional_mode(&object);
            let mut commit_options = PhpArray::new();
            commit_options.insert("session", Value::Object(object));
            commit_options.union(&self.strip_transaction_options(options));
            with_transaction(
                &session,
                || self.do_commit(&commit_options),
                &transaction_options(dm, options),
            )?;
        } else {
            self.do_commit(options)?;
        }
        self.dispatch(event::POST_FLUSH, &ManagerEventArgs::new(dm.clone()))?;
        let collections = mem::take(&mut self.lock().visited_collections);
        for collection in collections.iter().flat_map(|(_, collections)| collections) {
            if let Some(collection) = PersistentCollection::from_object(collection) {
                collection.take_snapshot()?;
            }
        }
        let mut state = self.lock();
        state.insertions.clear();
        state.upserts.clear();
        state.updates.clear();
        state.deletions.clear();
        state.document_change_sets.clear();
        state.collection_updates.clear();
        state.collection_deletions.clear();
        state.has_scheduled_collections.clear();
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
                self.lifecycle
                    .post_persist(&class, document, session_of(options).as_ref())?;
            }
        }
        let insertions = self.lock().insertions.objects();
        for (class, documents) in self.classes_for_commit_action(insertions, false)? {
            self.get_document_persister(class.name())?
                .execute_inserts(&documents, options)?;
            for document in &documents {
                self.lifecycle
                    .post_persist(&class, document, session_of(options).as_ref())?;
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
        let session = session_of(options);
        for document in documents {
            self.lifecycle
                .pre_update(class, document, session.as_ref())?;
            if !self.get_document_change_set(document).is_empty()
                || self.has_scheduled_collections(document)
            {
                persister.update(document, options)?;
            }
            self.lifecycle
                .post_update(class, document, session.as_ref())?;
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
                    collection.clear_snapshot()?;
                }
            }
            self.lifecycle
                .post_remove(class, document, session_of(options).as_ref())?;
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
        let dm = self.dm()?;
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
                let collection: Object =
                    persistent_collection_for(&dm, &mapping, document, &value)?;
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
        recompute: bool,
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
            let is_change_tracking_notify = info.is_change_tracking_notify();
            let mut change_set = if is_change_tracking_notify && !recompute {
                self.get_document_change_set(document)
            } else {
                PhpArray::new()
            };
            let grid_fs_metadata_property = if info.is_file {
                info.get_field_mapping_by_db_field_name("metadata")
                    .ok()
                    .and_then(|mapping| util::string(mapping, "fieldName"))
            } else {
                None
            };
            for (prop, actual_value) in actual_data.iter() {
                let prop_name = util::key_string(prop);
                let mapping = info.field_mapping(&prop_name).cloned().unwrap_or_default();
                if util::is_true(&mapping, "notSaved")
                    || (info.is_file
                        && grid_fs_metadata_property.as_deref() != Some(prop_name.as_str()))
                {
                    continue;
                }
                let org_value = original_data.get(prop).cloned().unwrap_or_default();
                if identical(&org_value, actual_value) {
                    let Some(collection) = PersistentCollection::of(actual_value) else {
                        continue;
                    };
                    // consider dirty collections as changed as well
                    if !collection.is_dirty()?
                        && !self.is_collection_scheduled_for_deletion(actual_value)
                    {
                        continue;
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
                if is_change_tracking_notify {
                    continue;
                }
                if util::isset(&mapping, "reference") && util::is_true(&mapping, "isInverseSide") {
                    continue;
                }
                // Persistent collection was exchanged with the "originally"
                // created one. This can only mean it was cloned and replaced
                // on another document.
                let actual_value =
                    &self.with_own_collection(actual_value, document, class, &prop_name)?;
                if type_name == MANY {
                    change_set.insert(
                        prop.clone(),
                        Value::Array(PhpArray::list([org_value.clone(), actual_value.clone()])),
                    );
                    /* If original collection was exchanged with a non-empty value
                     * and $set will be issued, there is no need to $unset it first
                     */
                    let strategy = util::string(&mapping, "strategy").unwrap_or_default();
                    if class_metadata::uses_set(&strategy)
                        && let Some(collection) = PersistentCollection::of(actual_value)
                        && collection.is_dirty()?
                    {
                        continue;
                    }
                    if !identical(&org_value, actual_value)
                        && PersistentCollection::of(&org_value).is_some()
                        && let Value::Object(original) = &org_value
                    {
                        self.schedule_collection_deletion(original)?;
                    }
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
                    state.original_document_data.insert(id, actual_data);
                }
                self.schedule_for_update(document)?;
            }
        } else {
            self.lock()
                .original_document_data
                .insert(id, actual_data.clone());
            let mut change_set = PhpArray::new();
            for (prop, actual_value) in actual_data.iter() {
                let prop_name = util::key_string(prop);
                let actual_value =
                    &self.with_own_collection(actual_value, document, class, &prop_name)?;
                let mapping = info.field_mapping(&prop_name).cloned().unwrap_or_default();
                if util::isset(&mapping, "reference") && util::is_true(&mapping, "isInverseSide") {
                    continue;
                }
                change_set.insert(
                    prop.clone(),
                    Value::Array(PhpArray::list([Value::Null, actual_value.clone()])),
                );
            }
            self.lock().document_change_sets.insert(id, change_set);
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
                persistent_collection::loaded_elements_of(&value)?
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
                        // instance of $value is the same as it was previously
                        // otherwise there would be change set already in place
                        change_set.insert(
                            field.as_str(),
                            Value::Array(PhpArray::list([value.clone(), value.clone()])),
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
        if let Value::Object(object) = value
            && object_is_lazy(object)
        {
            return Ok(());
        }
        if let Value::Object(object) = value
            && let Some(collection) = PersistentCollection::from_object(object)
            && collection.is_dirty()?
            && let Some(owner) = collection.get_owner()
            && (util::is_true(assoc, "isOwningSide") || embedded)
        {
            let top_or_existing_document = !is_new_parent || !class.is_embedded_document();
            if top_or_existing_document || strategy.as_deref().is_some_and(class_metadata::uses_set)
            {
                self.schedule_collection_update(object)?;
            }
            let topmost_owner = oid(&self.get_owning_document(&owner)?);
            {
                let mut state = self.lock();
                match state
                    .visited_collections
                    .iter_mut()
                    .find(|(id, _)| *id == topmost_owner)
                {
                    Some((_, collections)) => collections.push(object.clone()),
                    None => state
                        .visited_collections
                        .push((topmost_owner, vec![object.clone()])),
                }
            }
            if util::not_empty(assoc, "orphanRemoval") || embedded {
                collection.initialize()?;
                for orphan in collection.get_deleted_documents()? {
                    self.schedule_orphan_removal(&orphan);
                }
            }
        }
        // Look through the documents, and in any of their associations,
        // for transient (new) documents, recursively. ("Persistence by reachability")
        // Unwrap. Uninitialized collections will simply be empty.
        let entries: Vec<(Key, Value)> = if many {
            persistent_collection::loaded_elements_of(value)?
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
                            entry = util::clone_object(&entry)?;
                            if many {
                                // must use unwrapped value to not trigger orphan removal
                                set_unwrapped(value, &key, &entry)?;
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
                    if many && let Value::Object(collection) = value {
                        collection.offset_unset(&key.to_value()).transpose()?;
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
        self.lifecycle.pre_persist(class, document)?;
        let id = oid(document);
        let mut upsert = false;
        let info = class.read().clone();
        if info.identifier.is_some() {
            let mut id_value = class.get_identifier_value(document)?;
            upsert = !info.is_embedded_document
                && info.time_series_options.is_none()
                && !id_value.is_null();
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
        if !object_is_lazy(document) {
            self.listen_to(document)?;
        }
        Ok(true)
    }

    /// `$document->addPropertyChangedListener($this)`, for a document that
    /// implements `NotifyPropertyChanged`.
    pub(crate) fn listen_to(&self, document: &Object) -> Result<(), Thrown> {
        if document.instance_of(NOTIFY_PROPERTY_CHANGED) {
            let listener = Value::Object(Arc::new(PropertyListener(self.dm.clone())));
            object::invoke(
                document,
                "addPropertyChangedListener",
                Call::with(&[listener]),
            )?;
        }
        Ok(())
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
        // Check for a version field, if available, to avoid a DB lookup.
        let version_field = {
            let info = class.read();
            info.version_field.clone().filter(|_| info.is_versioned)
        };
        if let Some(field) = version_field {
            return Ok(if class.get_field_value(document, &field)?.is_truthy() {
                STATE_DETACHED
            } else {
                STATE_NEW
            });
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
                if class.read().is_file {
                    return Err(mongodb_exception::cannot_persist_grid_fs_file(class.name()));
                }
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
                            object = util::clone_object(&object)?;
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
                    let related = self.with_own_collection(&related, document, class, &field)?;
                    let strategy = util::string(&mapping, "strategy").unwrap_or_default();
                    // Unwrap so that foreach() does not initialize
                    let elements = persistent_collection::loaded_elements_of(&related)?;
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
                                object = util::clone_object(&object)?;
                                set_unwrapped(&related, key, &object)?;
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
            self.initialize_object(document)?;
            let related = class.accessor_value(document, &field)?;
            // If its a PersistentCollection initialization is intended! No unwrap!
            for object in related_objects(&related)? {
                self.do_remove(&object, visited)?;
            }
        }
        match self.get_document_state(document, None)? {
            STATE_NEW | STATE_REMOVED => {}
            STATE_MANAGED => {
                self.lifecycle.pre_remove(&class, document)?;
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
                state.has_scheduled_collections.remove(&id);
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
            for object in loaded_related_objects(&related)? {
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
            for object in loaded_related_objects(&related)? {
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
                let persisters = mem::take(&mut state.persisters);
                let visited_collections = mem::take(&mut state.visited_collections);
                *state = State::default();
                state.commits_in_progress = commits_in_progress;
                state.persisters = persisters;
                state.visited_collections = visited_collections;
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

    /// `fixPersistentCollectionOwnership($coll, $document, $class,
    /// $propName)`: the value itself, unless it is the collection of another
    /// document. Then the document gets a copy.
    fn with_own_collection(
        &self,
        value: &Value,
        document: &Object,
        class: &ClassMetadata,
        property: &str,
    ) -> Result<Value, Thrown> {
        let Some(collection) = PersistentCollection::of(value) else {
            return Ok(value.clone());
        };
        let mapping = || {
            class
                .read()
                .field_mapping(property)
                .cloned()
                .unwrap_or_default()
        };
        let Some(owner) = collection.get_owner() else {
            // cloned
            collection.set_owner(document, mapping());
            return Ok(value.clone());
        };
        if util::same(&owner, document) {
            return Ok(value.clone());
        }
        // no clone, we have to fix
        // we have to do this otherwise the cols share state
        collection.initialize()?;
        let copy = collection.clone_collection()?;
        copy.set_owner(document, mapping());
        let copy = Value::Object(copy);
        class.set_accessor_value(document, property, copy.clone())?;
        if self.is_scheduled_for_update(document) {
            self.set_original_document_property(document, property, copy.clone());
        }
        Ok(copy)
    }

    /// `scheduleCollectionDeletion($coll)`.
    ///
    /// # Errors
    ///
    /// When the collection's owner cannot be scheduled.
    pub fn schedule_collection_deletion(&self, collection: &Object) -> Result<(), Thrown> {
        let id = oid(collection);
        {
            let mut state = self.lock();
            state.collection_updates.remove(id);
            if state.collection_deletions.contains(id) {
                return Ok(());
            }
            state.collection_deletions.insert(id, collection.clone());
        }
        self.schedule_collection_owner(collection)
    }

    /// `isCollectionScheduledForDeletion($coll)`.
    pub fn is_collection_scheduled_for_deletion(&self, collection: &Value) -> bool {
        collection
            .as_object()
            .is_some_and(|c| self.lock().collection_deletions.contains(oid(c)))
    }

    /// `unscheduleCollectionDeletion($coll)`.
    ///
    /// # Errors
    ///
    /// When the collection's topmost document is not known.
    pub fn unschedule_collection_deletion(&self, collection: &Object) -> Result<(), Thrown> {
        self.unschedule_collection(collection, |state| &mut state.collection_deletions)
    }

    /// `unscheduleCollectionUpdate($coll)`.
    ///
    /// # Errors
    ///
    /// When the collection's topmost document is not known.
    pub fn unschedule_collection_update(&self, collection: &Object) -> Result<(), Thrown> {
        self.unschedule_collection(collection, |state| &mut state.collection_updates)
    }

    fn unschedule_collection(
        &self,
        collection: &Object,
        list: fn(&mut State) -> &mut Scheduled,
    ) -> Result<(), Thrown> {
        let Some(owner) =
            PersistentCollection::from_object(collection).and_then(PersistentCollection::get_owner)
        else {
            return Ok(());
        };
        let id = oid(collection);
        if !list(&mut self.lock()).contains(id) {
            return Ok(());
        }
        let topmost_owner = oid(&self.get_owning_document(&owner)?);
        let mut state = self.lock();
        list(&mut state).remove(id);
        if let Some(collections) = state.has_scheduled_collections.get_mut(&topmost_owner) {
            collections.remove(id);
        }
        drop(state);
        Ok(())
    }

    /// `scheduleCollectionUpdate($coll)`.
    ///
    /// # Errors
    ///
    /// When the collection's owner cannot be scheduled.
    pub fn schedule_collection_update(&self, collection: &Object) -> Result<(), Thrown> {
        let strategy = PersistentCollection::from_object(collection)
            .and_then(|c| util::string(&c.get_mapping(), "strategy"))
            .unwrap_or_default();
        if class_metadata::uses_set(&strategy) {
            /* There is no need to $unset collection if it will be $set later
             * This is NOP if collection is not scheduled for deletion */
            self.unschedule_collection_deletion(collection)?;
        }
        let id = oid(collection);
        {
            let mut state = self.lock();
            if state.collection_updates.contains(id) {
                return Ok(());
            }
            state.collection_updates.insert(id, collection.clone());
        }
        self.schedule_collection_owner(collection)
    }

    /// `isCollectionScheduledForUpdate($coll)`.
    pub fn is_collection_scheduled_for_update(&self, collection: &Value) -> bool {
        collection
            .as_object()
            .is_some_and(|c| self.lock().collection_updates.contains(oid(c)))
    }

    /// `getVisitedCollections($document)`.
    pub fn get_visited_collections(&self, document: &Object) -> Vec<Object> {
        let id = oid(document);
        self.lock()
            .visited_collections
            .iter()
            .find(|(owner, _)| *owner == id)
            .map_or_default(|(_, collections)| collections.clone())
    }

    /// `getScheduledCollections($document)`.
    pub fn get_scheduled_collections(&self, document: &Object) -> Vec<Object> {
        self.lock()
            .has_scheduled_collections
            .get(&oid(document))
            .map_or_default(Scheduled::objects)
    }

    /// `hasScheduledCollections($document)`.
    pub fn has_scheduled_collections(&self, document: &Object) -> bool {
        self.lock()
            .has_scheduled_collections
            .contains_key(&oid(document))
    }

    /// `scheduleCollectionOwner($coll)`: the topmost document gets an
    /// update. A collection inside a collection with an atomic strategy is
    /// written with that one.
    fn schedule_collection_owner(&self, collection: &Object) -> Result<(), Thrown> {
        let Some(owner) =
            PersistentCollection::from_object(collection).and_then(PersistentCollection::get_owner)
        else {
            return Ok(());
        };
        let document = self.get_owning_document(&owner)?;
        self.lock()
            .has_scheduled_collections
            .entry(oid(&document))
            .or_default()
            .insert(oid(collection), collection.clone());
        if !util::same(&document, &owner) {
            let mut parent = Some(owner);
            let mut mapping = PhpArray::new();
            while let Some((association, next, _)) =
                parent.and_then(|p| self.get_parent_association(&p))
            {
                mapping = association;
                parent = next;
            }
            let strategy = util::string(&mapping, "strategy").unwrap_or_default();
            if class_metadata::is_atomic(&strategy) {
                let field = util::string(&mapping, "fieldName").unwrap_or_default();
                if let Value::Object(atomic) = self
                    .metadata(&document)?
                    .get_field_value(&document, &field)?
                {
                    self.schedule_collection_update(&atomic)?;
                }
                self.unschedule_collection_deletion(collection)?;
                self.unschedule_collection_update(collection)?;
            }
        }
        if self.is_document_scheduled(&document) {
            return Ok(());
        }
        self.schedule_for_update(&document)
    }

    /// `loadCollection($collection)`: the elements of a persistent
    /// collection, then `postCollectionLoad`.
    ///
    /// # Errors
    ///
    /// `PersistentCollectionException` for a collection without an owner;
    /// what the query throws.
    pub fn load_collection(&self, collection: &Object) -> Result<(), Thrown> {
        let Some(persistent) = PersistentCollection::from_object(collection) else {
            return Ok(());
        };
        let owner = persistent
            .get_owner()
            .ok_or_else(exception::owner_required_to_load_collection)?;
        self.get_document_persister(owner.class())?
            .load_collection(persistent)?;
        self.lifecycle.post_collection_load(collection)
    }

    /// `lock($document, $lockMode, $lockVersion)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a document that is not managed;
    /// `LockException` when it does not have a version or has another one.
    pub fn lock_document(
        &self,
        document: &Object,
        lock_mode: i64,
        lock_version: Option<&Value>,
    ) -> Result<(), Thrown> {
        if self.get_document_state(document, None)? != STATE_MANAGED {
            return Err(mongodb_exception::invalid_argument(
                "Document is not MANAGED.",
            ));
        }
        let class = self.metadata(document)?;
        match lock_mode {
            lock_mode::OPTIMISTIC => {
                let (versioned, field) = {
                    let info = class.read();
                    (
                        info.is_versioned,
                        info.version_field.clone().unwrap_or_default(),
                    )
                };
                if !versioned {
                    return Err(mongodb_exception::not_versioned(document.class()));
                }
                if let Some(expected) = lock_version {
                    let actual = class.accessor_value(document, &field)?;
                    if !identical(&actual, expected) {
                        return Err(mongodb_exception::lock_failed_version_missmatch(
                            document, expected, &actual,
                        ));
                    }
                }
                Ok(())
            }
            lock_mode::PESSIMISTIC_READ | lock_mode::PESSIMISTIC_WRITE => self
                .get_document_persister(class.name())?
                .lock(document, lock_mode),
            _ => Ok(()),
        }
    }

    /// `unlock($document)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a document that is not managed.
    pub fn unlock_document(&self, document: &Object) -> Result<(), Thrown> {
        if self.get_document_state(document, None)? != STATE_MANAGED {
            return Err(mongodb_exception::invalid_argument(
                "Document is not MANAGED.",
            ));
        }
        self.get_document_persister(document.class())?
            .unlock(document)
    }

    /// `propertyChanged($sender, $propertyName, $oldValue, $newValue)`: what
    /// a document with the `NOTIFY` change tracking tells.
    ///
    /// # Errors
    ///
    /// For a class without metadata.
    #[expect(
        clippy::significant_drop_tightening,
        reason = "what the guard gives is used to the end"
    )]
    pub fn property_changed(
        &self,
        sender: &Object,
        property_name: &str,
        old_value: Value,
        new_value: Value,
    ) -> Result<(), Thrown> {
        let class = self.metadata(sender)?;
        if class.read().field_mapping(property_name).is_none() {
            return Ok(()); // ignore non-persistent fields
        }
        {
            let mut state = self.lock();
            let change_set = state.document_change_sets.entry(oid(sender)).or_default();
            // Keep the original value of a field already in the change set:
            // the listener reports the value before each change, not the
            // persisted one.
            let old_value = match util::get(change_set, property_name) {
                Value::Array(pair) => pair.values().next().cloned().unwrap_or_default(),
                _ => old_value,
            };
            change_set.insert(
                property_name,
                Value::Array(PhpArray::list([old_value, new_value])),
            );
        }
        self.schedule_for_synchronization(sender)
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
        hints: &Hints,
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
                self.listen_to(&document)?;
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

    /// `getScheduledCollectionDeletions()`.
    pub fn get_scheduled_collection_deletions(&self) -> Vec<Object> {
        self.lock().collection_deletions.objects()
    }

    /// `getScheduledCollectionUpdates()`.
    pub fn get_scheduled_collection_updates(&self) -> Vec<Object> {
        self.lock().collection_updates.objects()
    }

    /// `initializeObject($obj)`: runs the initializer of a lazy document.
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn initialize_object(&self, object: &Object) -> Result<(), Thrown> {
        if let Some(collection) = PersistentCollection::from_object(object) {
            return collection.initialize();
        }
        DocumentObject::of(&**object).map_or(Ok(()), DocumentObject::initialize)
    }

    /// `isUninitializedObject($obj)`: whether it is a document or a
    /// persistent collection that is not loaded yet.
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn is_uninitialized_object(&self, object: &Value) -> bool {
        PersistentCollection::of(object).map_or_else(
            || object.as_object().is_some_and(object_is_lazy),
            |collection| !collection.is_initialized(),
        )
    }

    /// `stripTransactionOptions($options)`: without those that only a
    /// transaction has.
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn strip_transaction_options(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        for name in TRANSACTION_OPTIONS {
            options.remove(&Key::from(name));
        }
        options
    }

    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    fn use_transaction(&self, dm: &DocumentManager, options: &PhpArray) -> bool {
        match util::get(options, "withTransaction") {
            Value::Null => dm.get_configuration().is_transactional_flush_enabled(),
            flag => flag.is_truthy(),
        }
    }
}

fn object_is_lazy(object: &Object) -> bool {
    DocumentObject::of(&**object).is_some_and(DocumentObject::is_uninitialized_lazy_object)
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

/// [`related_objects`], without loading a collection.
fn loaded_related_objects(value: &Value) -> Result<Vec<Object>, Thrown> {
    match PersistentCollection::of(value) {
        Some(collection) => Ok(collection
            .unwrapped()?
            .values()
            .filter_map(Value::as_object)
            .cloned()
            .collect()),
        None => related_objects(value),
    }
}

/// `$collection->unwrap()[$key] = $document`.
fn set_unwrapped(collection: &Value, key: &Key, document: &Object) -> Result<(), Thrown> {
    let inner = match PersistentCollection::of(collection) {
        Some(collection) => collection.unwrap(),
        None => match collection {
            Value::Object(collection) => collection.clone(),
            _ => return Ok(()),
        },
    };
    inner
        .offset_set(Some(&key.to_value()), Value::Object(document.clone()))
        .transpose()?;
    Ok(())
}

/// The persistent collection for a value that a document's field holds: it
/// is dirty unless it is empty.
///
/// # Errors
///
/// What the collection, or its factory, throws.
pub(crate) fn persistent_collection_for(
    dm: &Arc<DocumentManager>,
    mapping: &PhpArray,
    owner: &Object,
    value: &Value,
) -> Result<Arc<PersistentCollection>, Thrown> {
    let inner: Object = match value {
        Value::Object(object) if object.instance_of(COLLECTION) => object.clone(),
        other => ArrayCollectionObject::new(persistent_collection::elements_of(other)?),
    };
    let collection = dm
        .get_configuration()
        .get_persistent_collection_factory()
        .create(dm, mapping, Some(inner))?;
    collection.set_owner(owner, mapping.clone());
    collection.set_dirty(!collection.unwrapped()?.is_empty());
    Ok(collection)
}

/// `$options['session']`.
fn session_of(options: &PhpArray) -> Option<Object> {
    util::get(options, "session").as_object().cloned()
}

/// `getTransactionOptions($options)`.
fn transaction_options(dm: &DocumentManager, options: &PhpArray) -> PhpArray {
    let merged = PhpArray::merge(&[
        &dm.get_configuration().get_default_commit_options(),
        options,
    ]);
    let mut result = PhpArray::new();
    for (key, value) in merged.iter() {
        if TRANSACTION_OPTIONS.contains(&util::key_string(key).as_str()) {
            result.insert(key.clone(), value.clone());
        }
    }
    result
}

/// `withTransaction($session, $callback, $transactionOptions)`: it tries
/// again after a transient error, at most two times in all.
fn with_transaction(
    session: &Session,
    callback: impl Fn() -> Result<(), Thrown>,
    options: &PhpArray,
) -> Result<(), Thrown> {
    /// `RuntimeException` of the driver, with this label.
    fn has_label(error: &Thrown, label: &str) -> bool {
        has_error_label(error, label)
    }
    const MAX_TIME_MS_EXPIRED: i64 = 50;
    let mut attempts = 0;
    'transaction: loop {
        session.start_transaction(options)?;
        attempts += 1;
        let abort = attempts >= 2;
        if let Err(error) = callback() {
            if session.is_in_transaction() {
                session.abort_transaction()?;
            }
            if has_label(&error, "TransientTransactionError") && !abort {
                continue;
            }
            return Err(error);
        }
        if !session.is_in_transaction() {
            // Assume callback intentionally ended the transaction
            return Ok(());
        }
        loop {
            let Err(error) = session.commit_transaction() else {
                // Transaction was successful
                return Ok(());
            };
            if error.code != MAX_TIME_MS_EXPIRED
                && has_label(&error, "UnknownTransactionCommitResult")
                && !abort
            {
                // Retry committing the transaction
                continue;
            }
            if has_label(&error, "TransientTransactionError") && !abort {
                // Restart the transaction, invoking the callback again
                continue 'transaction;
            }
            return Err(error);
        }
    }
}

/// The unit of work as the `PropertyChangedListener` of a document.
#[derive(Debug)]
struct PropertyListener(Weak<DocumentManager>);

impl PhpObject for PropertyListener {
    fn class(&self) -> &str {
        UnitOfWork::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [
            UnitOfWork::CLASS,
            "Doctrine\\Persistence\\PropertyChangedListener",
        ]
        .iter()
        .any(|known| known.eq_ignore_ascii_case(class))
    }

    fn methods(&self) -> Vec<String> {
        vec!["propertyChanged".to_owned()]
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        if !name.eq_ignore_ascii_case("propertyChanged") {
            return None;
        }
        let argument = |i: usize| arguments.get(i).cloned().unwrap_or_default();
        let (Some(dm), Value::Object(sender)) = (self.0.upgrade(), argument(0)) else {
            return Some(Ok(Value::Null));
        };
        Some(
            util::to_string(&argument(1))
                .and_then(|property| {
                    dm.get_unit_of_work().property_changed(
                        &sender,
                        &property.to_string_lossy(),
                        argument(2),
                        argument(3),
                    )
                })
                .map(|()| Value::Null),
        )
    }
}

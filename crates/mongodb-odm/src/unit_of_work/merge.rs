//! `UnitOfWork::merge()`.
//!
//! Upstream: none

#![expect(clippy::disallowed_types, reason = "the class metadata are shared")]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};

use super::{STATE_DETACHED, STATE_MANAGED, STATE_REMOVED, UnitOfWork, identical, related_objects};
use crate::mapping::class_metadata::{ClassMetadata, MANY, ONE};
use crate::object::DocumentObject;
use crate::persistent_collection::PersistentCollection;
use crate::{mongodb_exception, util};

/// The documents that were visited, and the managed document of each.
type Visited = Vec<(Object, Object)>;

fn property(document: &Object, name: &str) -> Value {
    DocumentObject::of(&**document)
        .and_then(|object| object.get(name))
        .unwrap_or_default()
}

fn set_property(document: &Object, name: &str, value: Value) {
    if let Some(object) = DocumentObject::of(&**document) {
        object.set(name, value);
    }
}

impl UnitOfWork {
    /// `merge($document)`: the state of the document goes to the managed
    /// document with the same identifier, or to a new one, which is returned.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` when the managed document is removed;
    /// `LockException` when it has another version; what the database
    /// throws.
    pub fn merge(&self, document: &Object) -> Result<Object, Thrown> {
        self.do_merge(document, &mut Visited::new(), None)
    }

    fn do_merge(
        &self,
        document: &Object,
        visited: &mut Visited,
        previous: Option<(&Object, &PhpArray)>,
    ) -> Result<Object, Thrown> {
        if let Some((_, managed)) = visited
            .iter()
            .find(|(known, _)| util::same(known, document))
        {
            return Ok(managed.clone()); // Prevent infinite recursion
        }
        visited.push((document.clone(), document.clone())); // mark visited
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document.class())?;
        // First we assume DETACHED, although it can still be NEW but we can
        // avoid an extra DB round trip this way. If it is not MANAGED but has
        // an identity, we need to fetch it from the DB anyway in order to
        // merge. MANAGED documents are ignored by the merge operation.
        let mut managed_copy = document.clone();
        if self.get_document_state(document, Some(STATE_DETACHED))? != STATE_MANAGED {
            self.initialize_object(document)?;
            managed_copy = self.managed_copy_of(&class, document)?;
            let version_field = {
                let info = class.read();
                info.version_field.clone().filter(|_| info.is_versioned)
            };
            if let Some(field) = version_field {
                let managed_version = class.accessor_value(&managed_copy, &field)?;
                let version = class.accessor_value(document, &field)?;
                // Throw exception if versions don't match
                if !identical(&managed_version, &version) {
                    return Err(mongodb_exception::lock_failed_version_missmatch(
                        document,
                        &version,
                        &managed_version,
                    ));
                }
            }
            self.merge_properties(&class, document, &managed_copy)?;
            if class.read().is_change_tracking_deferred_explicit() {
                self.schedule_for_synchronization(document)?;
            }
        }
        if let Some((previous, mapping)) = previous {
            let field = util::string(mapping, "fieldName").unwrap_or_default();
            let previous_class = dm.get_class_metadata(previous.class())?;
            let managed = Value::Object(managed_copy.clone());
            if util::string(mapping, "type").as_deref() == Some(ONE) {
                previous_class.set_accessor_value(previous, &field, managed)?;
            } else {
                if let Value::Object(collection) =
                    previous_class.accessor_value(previous, &field)?
                {
                    collection.call_method("add", &[managed]).transpose()?;
                }
                if util::string(mapping, "type").as_deref() == Some(MANY)
                    && let Some(mapped_by) = util::string(mapping, "mappedBy")
                {
                    class.set_accessor_value(
                        &managed_copy,
                        &mapped_by,
                        Value::Object(previous.clone()),
                    )?;
                }
            }
        }
        // Mark the managed copy visited as well
        visited.push((managed_copy.clone(), managed_copy.clone()));
        self.cascade_merge(&class, document, &managed_copy, visited)?;
        Ok(managed_copy)
    }

    /// The document to merge into: from the database, or a new one.
    fn managed_copy_of(
        &self,
        class: &Arc<ClassMetadata>,
        document: &Object,
    ) -> Result<Object, Thrown> {
        let id = match class.identifier() {
            Some(_) => class.get_identifier_object(document)?,
            None => Value::Null,
        };
        // Try to fetch document from the database
        if !class.is_embedded_document()
            && !id.is_null()
            && let Some(managed) = self.dm()?.find(class.name(), &id)?
        {
            // Managed copy may be removed in which case we can't merge
            if self.get_document_state(&managed, None)? == STATE_REMOVED {
                return Err(mongodb_exception::invalid_argument(
                    "Removed entity detected during merge. Cannot merge with a removed entity.",
                ));
            }
            self.initialize_object(&managed)?;
            return Ok(managed);
        }
        // Create a new managed instance
        let managed = class.new_instance()?;
        if !id.is_null() {
            class.set_identifier_value(&managed, &id)?;
        }
        self.persist_new(class, &managed)?;
        Ok(managed)
    }

    /// Merges the state of the document into the managed document.
    fn merge_properties(
        &self,
        class: &ClassMetadata,
        document: &Object,
        managed_copy: &Object,
    ) -> Result<(), Thrown> {
        let Some(source) = DocumentObject::of(&**document) else {
            return Ok(());
        };
        let notify = class.read().is_change_tracking_notify();
        for name in source.property_names() {
            if !source.is_initialized(&name) {
                continue;
            }
            let mapping = class.read().association_mapping(&name).cloned();
            let value = property(document, &name);
            match mapping {
                None if class.identifier().as_deref() == Some(name.as_str()) => {}
                None => set_property(managed_copy, &name, value),
                Some(mapping) if util::string(&mapping, "type").as_deref() == Some(ONE) => {
                    if self.is_uninitialized_object(&value) {
                        // Do not merge fields marked lazy that have not been fetched
                        continue;
                    }
                    match &value {
                        Value::Object(other) if !util::is_true(&mapping, "isCascadeMerge") => {
                            let other =
                                self.merged_reference(&mapping, other, managed_copy, &name)?;
                            set_property(managed_copy, &name, other);
                        }
                        Value::Object(_) => {}
                        _ => set_property(managed_copy, &name, Value::Null),
                    }
                }
                Some(mapping) => {
                    if !self.merge_collection(
                        class,
                        &mapping,
                        document,
                        &value,
                        managed_copy,
                        &name,
                    )? {
                        continue;
                    }
                }
            }
            if notify {
                // Just treat all properties as changed, there is no other choice.
                let value = property(managed_copy, &name);
                self.property_changed(managed_copy, &name, Value::Null, value)?;
            }
        }
        Ok(())
    }

    /// The document for a reference that merge does not cascade to: for a
    /// detached one, the managed document or a proxy.
    fn merged_reference(
        &self,
        mapping: &PhpArray,
        other: &Object,
        managed_copy: &Object,
        name: &str,
    ) -> Result<Value, Thrown> {
        if self.get_document_state(other, None)? != STATE_DETACHED {
            return Ok(Value::Object(other.clone()));
        }
        let dm = self.dm()?;
        let target_document =
            util::string(mapping, "targetDocument").unwrap_or_else(|| other.class().to_owned());
        let target = dm.get_class_metadata(&target_document)?;
        let related_id = target.get_identifier_object(other)?;
        if let Value::Object(current) = property(managed_copy, name) {
            self.remove_from_identity_map(&current)?;
        }
        if !target.read().sub_classes.is_empty() {
            return Ok(dm
                .find(target.name(), &related_id)?
                .map_or(Value::Null, Value::Object));
        }
        let proxy = dm.get_proxy_factory().get_proxy(&target, &related_id)?;
        let mut data = PhpArray::new();
        data.insert(
            target.identifier().unwrap_or_default().as_str(),
            related_id.clone(),
        );
        self.register_managed(&proxy, &related_id, data)?;
        Ok(Value::Object(proxy))
    }

    /// `false` when the collection is left as it is.
    fn merge_collection(
        &self,
        class: &ClassMetadata,
        mapping: &PhpArray,
        document: &Object,
        value: &Value,
        managed_copy: &Object,
        name: &str,
    ) -> Result<bool, Thrown> {
        let cascade = util::is_true(mapping, "isCascadeMerge");
        if PersistentCollection::of(value).is_some_and(|collection| !collection.is_initialized())
            && !cascade
        {
            // Do not merge fields marked lazy that have not been fetched.
            // Keep the lazy persistent collection of the managed copy.
            return Ok(false);
        }
        let mut managed = property(managed_copy, name);
        if !managed.is_truthy() {
            let dm = self.dm()?;
            let collection = dm
                .get_configuration()
                .get_persistent_collection_factory()
                .create(&dm, mapping, None)?;
            collection.set_owner(managed_copy, mapping.clone());
            managed = Value::Object(collection);
            set_property(managed_copy, name, managed.clone());
            self.set_original_document_property(document, name, managed.clone());
        }
        // Note: do not process association's target documents. They will be
        // handled during the cascade. Initialize and, if necessary, clear
        // $managedCol for now.
        if cascade && let Some(collection) = PersistentCollection::of(&managed) {
            collection.initialize()?;
            // If $managedCol differs from the merged collection, clear and set dirty
            if !collection.is_empty()? && !identical(&managed, value) {
                collection.unwrap().call_method("clear", &[]).transpose()?;
                collection.set_dirty(true);
                if util::is_true(mapping, "isOwningSide")
                    && class.read().is_change_tracking_notify()
                {
                    self.schedule_for_synchronization(managed_copy)?;
                }
            }
        }
        Ok(true)
    }

    fn cascade_merge(
        &self,
        class: &ClassMetadata,
        document: &Object,
        managed_copy: &Object,
        visited: &mut Visited,
    ) -> Result<(), Thrown> {
        for (field, mapping) in class.association_mappings() {
            if !util::is_true(&mapping, "isCascadeMerge") {
                continue;
            }
            let related = class.accessor_value(document, &field)?;
            let same = matches!(
                (&related, class.accessor_value(managed_copy, &field)?),
                (Value::Object(a), Value::Object(b)) if util::same(a, &b)
            );
            if same && util::string(&mapping, "type").as_deref() == Some(MANY) {
                // Collections are the same, so there is nothing to do
                continue;
            }
            for document in related_objects(&related)? {
                self.do_merge(&document, visited, Some((managed_copy, &mapping)))?;
            }
        }
        Ok(())
    }
}

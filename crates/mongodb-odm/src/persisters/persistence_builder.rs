//! `Doctrine\ODM\MongoDB\Persisters\PersistenceBuilder`: turns a
//! document's change set into the data MongoDB stores.
//!
//! That is: insert documents,
//! `$set`/`$unset`/`$inc` updates, embedded documents and references. The
//! collections with a strategy that is not atomic are left to the
//! collection persister.
//!
//! Upstream: doctrine/mongodb-odm src/Persisters/PersistenceBuilder.php

#![expect(clippy::disallowed_types, reason = "the document manager is shared")]

use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::{
    self, ClassMetadata, EMBED_MANY, EMBED_ONE, MANY, REFERENCE_MANY, REFERENCE_ONE,
};
use crate::mapping::mapping_exception;
use crate::persistent_collection::{self, PersistentCollection};
use crate::unit_of_work::persistent_collection_for;
use crate::{mongodb_exception, types, util};

/// `PersistenceBuilder`.
#[derive(Debug, Clone)]
pub struct PersistenceBuilder {
    dm: Weak<DocumentManager>,
}

/// `$updateData[$operator][$name] = $value`.
fn add(update: &mut PhpArray, operator: &str, name: &str, value: Value) {
    let key = Key::from(operator);
    if !matches!(update.get(&key), Some(Value::Array(_))) {
        update.insert(key.clone(), Value::Array(PhpArray::new()));
    }
    if let Some(Value::Array(values)) = update.get_mut(&key) {
        values.insert(name, value);
    }
}

/// The update of an embedded document, below its path.
fn add_below(update: &mut PhpArray, prefix: &str, embedded: &PhpArray) {
    for (operator, values) in embedded.iter() {
        let Value::Array(values) = values else {
            continue;
        };
        for (key, value) in values.iter() {
            add(
                update,
                &util::key_string(operator),
                &format!("{prefix}.{}", util::key_string(key)),
                value.clone(),
            );
        }
    }
}

/// `[$old, $new]` of a change set entry.
fn change(pair: &Value) -> (Value, Value) {
    match pair {
        Value::Array(pair) => {
            let mut values = pair.values();
            (
                values.next().cloned().unwrap_or_default(),
                values.next().cloned().unwrap_or_default(),
            )
        }
        _ => (Value::Null, Value::Null),
    }
}

fn discriminator(class: &ClassMetadata) -> Result<Option<(String, Value)>, Thrown> {
    let info = class.read();
    let Some(field) = info.discriminator_field.clone() else {
        return Ok(None);
    };
    let value = match &info.discriminator_value {
        Some(Key::Int(i)) => Value::Int(*i),
        Some(Key::Str(s)) => Value::String(s.clone()),
        None => {
            if !info.discriminator_map.is_empty() {
                return Err(mapping_exception::unlisted_class_in_discriminator_map(
                    &info.name,
                ));
            }
            Value::from(info.name.as_str())
        }
    };
    Ok(Some((field, value)))
}

impl PersistenceBuilder {
    /// `new PersistenceBuilder($dm, $uow)`.
    pub fn new(dm: &Arc<DocumentManager>) -> Self {
        Self {
            dm: Arc::downgrade(dm),
        }
    }

    fn dm(&self) -> Result<Arc<DocumentManager>, Thrown> {
        self.dm
            .upgrade()
            .ok_or_else(mongodb_exception::document_manager_closed)
    }

    /// `prepareInsertData($document)`.
    pub fn prepare_insert_data(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let class = self.dm()?.get_class_metadata(document.class())?;
        let change_set = self
            .dm()?
            .get_unit_of_work()
            .get_document_change_set(document);
        let mut insert = PhpArray::new();
        for (field_name, mapping) in class.field_mappings() {
            let (_, new) = change(
                &change_set
                    .get(&Key::from(field_name.as_str()))
                    .cloned()
                    .unwrap_or_default(),
            );
            let name = util::string(&mapping, "name").unwrap_or_default();
            if new.is_null() {
                if util::is_true(&mapping, "nullable") {
                    insert.insert(name.as_str(), Value::Null);
                }
                continue;
            }
            match util::int(&mapping, "association") {
                None => {
                    let type_name = util::string(&mapping, "type").unwrap_or_default();
                    insert.insert(
                        name.as_str(),
                        types::get_type(&type_name)?.convert_to_database_value(&new)?,
                    );
                }
                Some(REFERENCE_ONE) => {
                    insert.insert(
                        name.as_str(),
                        self.prepare_referenced_document_value(&mapping, &new)?,
                    );
                }
                Some(EMBED_ONE) => {
                    insert.insert(
                        name.as_str(),
                        self.prepare_embedded_document_value(&mapping, &new, false)?,
                    );
                }
                Some(_) => {
                    // We're excluding collections using addToSet since there is a risk
                    // of duplicated entries stored in the collection
                    let store_empty = util::is_true(&mapping, "storeEmptyArray");
                    let strategy = util::string(&mapping, "strategy").unwrap_or_default();
                    if util::string(&mapping, "type").as_deref() == Some(MANY)
                        && !util::is_true(&mapping, "isInverseSide")
                        && let Value::Object(collection) = &new
                        && (store_empty
                            || (strategy != class_metadata::STORAGE_STRATEGY_ADD_TO_SET
                                && !persistent_collection::elements_of(&new)?.is_empty()))
                    {
                        insert.insert(
                            name.as_str(),
                            Value::Array(
                                self.prepare_associated_collection_value(collection, true)?,
                            ),
                        );
                    }
                }
            }
        }
        if let Some((field, value)) = discriminator(&class)? {
            insert.insert(field.as_str(), value);
        }
        Ok(insert)
    }

    /// `prepareUpdateData($document)`.
    pub fn prepare_update_data(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let class = self.dm()?.get_class_metadata(document.class())?;
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let change_set = uow.get_document_change_set(document);
        let mut update = PhpArray::new();
        for (field_name, pair) in change_set.iter() {
            let field_name = util::key_string(field_name);
            let mapping = class.get_field_mapping(&field_name)?;
            if !class.is_embedded_document() && util::not_empty(&mapping, "id") {
                continue;
            }
            let (old, new) = change(pair);
            let name = util::string(&mapping, "name").unwrap_or_default();
            let strategy = util::string(&mapping, "strategy").unwrap_or_default();
            if new.is_null() {
                if util::is_true(&mapping, "nullable") {
                    add(&mut update, "$set", &name, Value::Null);
                } else {
                    add(&mut update, "$unset", &name, Value::Bool(true));
                }
                continue;
            }
            let association = util::int(&mapping, "association");
            match association {
                None => {
                    let type_name = util::string(&mapping, "type").unwrap_or_default();
                    let type_ = types::get_type(&type_name)?;
                    if strategy == class_metadata::STORAGE_STRATEGY_INCREMENT {
                        let diff = type_.diff(&old, &new).unwrap_or_else(|| Ok(new.clone()))?;
                        add(
                            &mut update,
                            "$inc",
                            &name,
                            type_.convert_to_database_value(&diff)?,
                        );
                    } else {
                        add(
                            &mut update,
                            "$set",
                            &name,
                            type_.convert_to_database_value(&new)?,
                        );
                    }
                }
                Some(EMBED_ONE) => {
                    let Value::Object(embedded) = &new else {
                        continue;
                    };
                    if uow.is_scheduled_for_insert(embedded) {
                        add(
                            &mut update,
                            "$set",
                            &name,
                            self.prepare_embedded_document_value(&mapping, &new, false)?,
                        );
                    } else {
                        add_below(&mut update, &name, &self.prepare_update_data(embedded)?);
                    }
                }
                Some(REFERENCE_ONE) => {
                    add(
                        &mut update,
                        "$set",
                        &name,
                        self.prepare_referenced_document_value(&mapping, &new)?,
                    );
                }
                Some(EMBED_MANY | REFERENCE_MANY) => {
                    if !self.prepare_atomic_collection(&mapping, &old, &new, &mut update)?
                        && association == Some(EMBED_MANY)
                    {
                        self.prepare_embedded_elements(&name, &new, &mut update)?;
                    }
                }
                Some(_) => {}
            }
        }
        // collections that aren't dirty but could be subject to update are
        // excluded from change set, let's go through them now
        for collection in uow.get_scheduled_collections(document) {
            let mapping = PersistentCollection::from_object(&collection)
                .map_or_default(PersistentCollection::get_mapping);
            self.prepare_atomic_collection(
                &mapping,
                &Value::Null,
                &Value::Object(collection),
                &mut update,
            )?;
            // @ReferenceMany is handled by CollectionPersister
        }
        Ok(update)
    }

    /// `$set` or `$unset` for a collection with an atomic strategy that is
    /// scheduled: whether there is one.
    fn prepare_atomic_collection(
        &self,
        mapping: &PhpArray,
        old: &Value,
        new: &Value,
        update: &mut PhpArray,
    ) -> Result<bool, Thrown> {
        let strategy = util::string(mapping, "strategy").unwrap_or_default();
        if !class_metadata::is_atomic(&strategy) {
            return Ok(false);
        }
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let name = util::string(mapping, "name").unwrap_or_default();
        if uow.is_collection_scheduled_for_update(new)
            && let Value::Object(collection) = new
        {
            let value = self.prepare_associated_collection_value(collection, true)?;
            add(update, "$set", &name, Value::Array(value));
            return Ok(true);
        }
        for collection in [new, old] {
            if uow.is_collection_scheduled_for_deletion(collection)
                && let Value::Object(collection) = collection
            {
                add(update, "$unset", &name, Value::Bool(true));
                uow.unschedule_collection_deletion(collection)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The changes of the embedded documents of a collection that are not
    /// new.
    fn prepare_embedded_elements(
        &self,
        name: &str,
        collection: &Value,
        update: &mut PhpArray,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        for (key, embedded) in persistent_collection::elements_of(collection)?.iter() {
            let Value::Object(embedded) = embedded else {
                continue;
            };
            if dm.get_unit_of_work().is_scheduled_for_insert(embedded) {
                continue;
            }
            let prefix = format!("{name}.{}", util::key_string(key));
            add_below(update, &prefix, &self.prepare_update_data(embedded)?);
        }
        Ok(())
    }

    /// `prepareUpsertData($document)`.
    pub fn prepare_upsert_data(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let class = self.dm()?.get_class_metadata(document.class())?;
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let change_set = uow.get_document_change_set(document);
        let mut update = PhpArray::new();
        for (field_name, pair) in change_set.iter() {
            let field_name = util::key_string(field_name);
            let mapping = class.get_field_mapping(&field_name)?;
            let (old, new) = change(pair);
            let name = util::string(&mapping, "name").unwrap_or_default();
            let strategy = util::string(&mapping, "strategy").unwrap_or_default();
            if new.is_null() {
                if util::is_true(&mapping, "nullable") {
                    add(&mut update, "$setOnInsert", &name, Value::Null);
                }
                continue;
            }
            match util::int(&mapping, "association") {
                None => {
                    let type_name = util::string(&mapping, "type").unwrap_or_default();
                    let type_ = types::get_type(&type_name)?;
                    if !util::not_empty(&mapping, "id")
                        && strategy == class_metadata::STORAGE_STRATEGY_INCREMENT
                    {
                        let diff = type_.diff(&old, &new).unwrap_or_else(|| Ok(new.clone()))?;
                        add(
                            &mut update,
                            "$inc",
                            &name,
                            type_.convert_to_database_value(&diff)?,
                        );
                    } else {
                        add(
                            &mut update,
                            "$set",
                            &name,
                            type_.convert_to_database_value(&new)?,
                        );
                    }
                }
                Some(EMBED_ONE) => {
                    let Value::Object(embedded) = &new else {
                        continue;
                    };
                    if uow.is_scheduled_for_insert(embedded) {
                        add(
                            &mut update,
                            "$set",
                            &name,
                            self.prepare_embedded_document_value(&mapping, &new, false)?,
                        );
                    } else {
                        add_below(&mut update, &name, &self.prepare_upsert_data(embedded)?);
                    }
                }
                Some(REFERENCE_ONE) => {
                    add(
                        &mut update,
                        "$set",
                        &name,
                        self.prepare_referenced_document_value(&mapping, &new)?,
                    );
                }
                Some(_) => {
                    if util::string(&mapping, "type").as_deref() == Some(MANY)
                        && !util::is_true(&mapping, "isInverseSide")
                        && class_metadata::is_atomic(&strategy)
                        && let Value::Object(object) = &new
                        && let Some(collection) = PersistentCollection::from_object(object)
                        && collection.is_dirty()?
                    {
                        let value = self.prepare_associated_collection_value(object, true)?;
                        add(&mut update, "$set", &name, Value::Array(value));
                    }
                    // @EmbedMany and @ReferenceMany are handled by CollectionPersister
                }
            }
        }
        if let Some((field, value)) = discriminator(&class)? {
            add(&mut update, "$set", &field, value);
        }
        Ok(update)
    }

    /// `prepareReferencedDocumentValue($referenceMapping, $document)`.
    pub fn prepare_referenced_document_value(
        &self,
        mapping: &PhpArray,
        document: &Value,
    ) -> Result<Value, Thrown> {
        let Value::Object(document) = document else {
            return Err(mongodb_exception::invalid_argument(
                "Expected an object reference",
            ));
        };
        self.dm()?.create_reference(document, mapping)
    }

    /// `prepareEmbeddedDocumentValue($embeddedMapping, $embeddedDocument,
    /// $includeNestedCollections)`.
    pub fn prepare_embedded_document_value(
        &self,
        embedded_mapping: &PhpArray,
        embedded_document: &Value,
        include_nested_collections: bool,
    ) -> Result<Value, Thrown> {
        let Value::Object(document) = embedded_document else {
            return Err(mongodb_exception::invalid_argument(
                "Expected an embedded document object",
            ));
        };
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document.class())?;
        let mut data = PhpArray::new();
        for (field_name, mapping) in class.field_mappings() {
            if util::not_empty(&mapping, "notSaved") {
                continue;
            }
            let raw = class.accessor_value(document, &field_name)?;
            let value = if raw.is_null() {
                Value::Null
            } else {
                match util::int(&mapping, "association") {
                    None => {
                        let type_name = util::string(&mapping, "type").unwrap_or_default();
                        types::get_type(&type_name)?.convert_to_database_value(&raw)?
                    }
                    Some(EMBED_ONE | REFERENCE_ONE) => self.prepare_associated_document_value(
                        &mapping,
                        &raw,
                        include_nested_collections && util::isset(&mapping, "embedded"),
                    )?,
                    Some(_) => {
                        // Prepare persistent collection if it's not already one
                        let collection: Object = match &raw {
                            Value::Object(object)
                                if PersistentCollection::from_object(object).is_some() =>
                            {
                                object.clone()
                            }
                            _ => persistent_collection_for(&dm, &mapping, document, &raw)?,
                        };
                        // Skip PersistentCollections already scheduled for deletion
                        if !include_nested_collections
                            && dm
                                .get_unit_of_work()
                                .is_collection_scheduled_for_deletion(&raw)
                        {
                            Value::Null
                        } else {
                            Value::Array(self.prepare_associated_collection_value(
                                &collection,
                                include_nested_collections,
                            )?)
                        }
                    }
                }
            };
            if value.is_null() && !util::is_true(&mapping, "nullable") {
                continue;
            }
            let name = util::string(&mapping, "name").unwrap_or_default();
            data.insert(name.as_str(), value);
        }
        if !util::isset(embedded_mapping, "targetDocument") {
            let field = util::string(embedded_mapping, "discriminatorField")
                .unwrap_or_else(|| class_metadata::DEFAULT_DISCRIMINATOR_FIELD.to_owned());
            let map = util::array(embedded_mapping, "discriminatorMap");
            let value = if map.is_empty() {
                Value::from(class.name())
            } else {
                let found = map.iter().find(|(_, v)| {
                    util::to_string(v).is_ok_and(|s| s.as_bytes() == class.name().as_bytes())
                });
                match found {
                    Some((Key::Int(i), _)) => Value::Int(*i),
                    Some((Key::Str(s), _)) => Value::String(s.clone()),
                    None => {
                        return Err(mapping_exception::unlisted_class_in_discriminator_map(
                            class.name(),
                        ));
                    }
                }
            };
            data.insert(field.as_str(), value);
        }
        if let Some((field, value)) = discriminator(&class)? {
            data.insert(field.as_str(), value);
        }
        if data.is_empty() {
            return Ok(StdClass::object(PhpArray::new()));
        }
        Ok(Value::Array(data))
    }

    /// `prepareAssociatedDocumentValue($mapping, $document,
    /// $includeNestedCollections)`.
    pub fn prepare_associated_document_value(
        &self,
        mapping: &PhpArray,
        document: &Value,
        include_nested_collections: bool,
    ) -> Result<Value, Thrown> {
        if util::isset(mapping, "embedded") {
            return self.prepare_embedded_document_value(
                mapping,
                document,
                include_nested_collections,
            );
        }
        if util::isset(mapping, "reference") {
            return self.prepare_referenced_document_value(mapping, document);
        }
        Err(mongodb_exception::invalid_argument(
            "Mapping is neither embedded nor reference.",
        ))
    }

    /// `prepareAssociatedCollectionValue($coll, $includeNestedCollections)`:
    /// the collection is not scheduled any more.
    ///
    /// # Errors
    ///
    /// What loading the elements, or preparing them, throws.
    pub fn prepare_associated_collection_value(
        &self,
        collection: &Object,
        include_nested_collections: bool,
    ) -> Result<PhpArray, Thrown> {
        let Some(persistent) = PersistentCollection::from_object(collection) else {
            return Err(mongodb_exception::invalid_argument(
                "Expected a persistent collection",
            ));
        };
        let mapping = persistent.get_mapping();
        let embedded = util::isset(&mapping, "embedded");
        let mut data = PhpArray::new();
        for (key, value) in persistent.to_array()?.iter() {
            let prepared = if embedded {
                self.prepare_embedded_document_value(&mapping, value, include_nested_collections)?
            } else {
                self.prepare_referenced_document_value(&mapping, value)?
            };
            data.insert(key.clone(), prepared);
        }
        let strategy = util::string(&mapping, "strategy").unwrap_or_default();
        if class_metadata::is_list(&strategy) {
            data = PhpArray::list(data.values().cloned());
        }
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        uow.unschedule_collection_deletion(collection)?;
        uow.unschedule_collection_update(collection)?;
        Ok(data)
    }
}

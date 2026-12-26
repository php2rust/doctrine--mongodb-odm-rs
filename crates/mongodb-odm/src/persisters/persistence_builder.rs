//! `Doctrine\ODM\MongoDB\Persisters\PersistenceBuilder`: turns a
//! document's change set into the data MongoDB stores (insert documents,
//! `$set`/`$unset`/`$inc` updates, embedded documents and references).
//!
//! A changed collection is `$set` whole (`$unset` when it became empty
//! and empty arrays are not stored), as upstream does for the atomic
//! strategies; see the README for this difference.
//!
//! Upstream: doctrine/mongodb-odm src/Persisters/PersistenceBuilder.php

#![expect(clippy::disallowed_types, reason = "the document manager is shared")]

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::{
    self, ClassMetadata, EMBED_MANY, EMBED_ONE, MANY, REFERENCE_MANY, REFERENCE_ONE,
};
use crate::mapping::mapping_exception;
use crate::persistent_collection::{self, PersistentCollection};
use crate::{mongodb_exception, types, util};

/// `PersistenceBuilder`.
#[derive(Debug, Clone)]
pub struct PersistenceBuilder {
    dm: Arc<DocumentManager>,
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

/// Whether MongoDB holds two prepared values to be the same: equal scalars,
/// documents with the same fields in the same order, and BSON objects of the
/// same class with the same contents.
fn same_stored_value(a: &Value, b: &Value) -> bool {
    let same_fields = |a: &PhpArray, b: &PhpArray| {
        a.len() == b.len()
            && a.iter()
                .zip(b.iter())
                .all(|((k1, v1), (k2, v2))| k1 == k2 && same_stored_value(v1, v2))
    };
    match (a, b) {
        (Value::Array(a), Value::Array(b)) => same_fields(a, b),
        (Value::Object(a), Value::Object(b)) => {
            a.class() == b.class() && same_fields(&a.properties(), &b.properties())
        }
        _ => a.identical(b),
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
    pub const fn new(dm: Arc<DocumentManager>) -> Self {
        Self { dm }
    }

    /// `prepareInsertData($document)`.
    pub fn prepare_insert_data(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let class = self.dm.get_class_metadata(document.class())?;
        let change_set = self.dm.get_unit_of_work().get_document_change_set(document);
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
                    let store_empty = util::is_true(&mapping, "storeEmptyArray");
                    let empty = persistent_collection::elements_of(&new)?.is_empty();
                    if util::string(&mapping, "type").as_deref() == Some(MANY)
                        && !util::is_true(&mapping, "isInverseSide")
                        && (!empty || store_empty)
                    {
                        insert.insert(
                            name.as_str(),
                            Value::Array(
                                self.prepare_associated_collection_value(&mapping, &new, true)?,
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
        let class = self.dm.get_class_metadata(document.class())?;
        let uow = self.dm.get_unit_of_work();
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
                        for (cmd, values) in self.prepare_update_data(embedded)?.iter() {
                            let Value::Array(values) = values else {
                                continue;
                            };
                            for (key, value) in values.iter() {
                                add(
                                    &mut update,
                                    &util::key_string(cmd),
                                    &format!("{name}.{}", util::key_string(key)),
                                    value.clone(),
                                );
                            }
                        }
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
                    if util::is_true(&mapping, "isInverseSide") {
                        continue;
                    }
                    let elements = persistent_collection::elements_of(&new)?;
                    if elements.is_empty() && !util::is_true(&mapping, "storeEmptyArray") {
                        add(&mut update, "$unset", &name, Value::Bool(true));
                    } else {
                        add(
                            &mut update,
                            "$set",
                            &name,
                            Value::Array(
                                self.prepare_associated_collection_value(&mapping, &new, true)?,
                            ),
                        );
                    }
                }
                Some(_) => {}
            }
        }
        Ok(update)
    }

    /// `prepareUpsertData($document)`.
    pub fn prepare_upsert_data(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let class = self.dm.get_class_metadata(document.class())?;
        let uow = self.dm.get_unit_of_work();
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
                        for (cmd, values) in self.prepare_upsert_data(embedded)?.iter() {
                            let Value::Array(values) = values else {
                                continue;
                            };
                            for (key, value) in values.iter() {
                                add(
                                    &mut update,
                                    &util::key_string(cmd),
                                    &format!("{name}.{}", util::key_string(key)),
                                    value.clone(),
                                );
                            }
                        }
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
                        && PersistentCollection::of(&new)
                            .is_some_and(PersistentCollection::is_dirty)
                    {
                        add(
                            &mut update,
                            "$set",
                            &name,
                            Value::Array(
                                self.prepare_associated_collection_value(&mapping, &new, true)?,
                            ),
                        );
                    }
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
        self.dm.create_reference(document, mapping)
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
        let class = self.dm.get_class_metadata(document.class())?;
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
                    Some(_) => Value::Array(self.prepare_associated_collection_value(
                        &mapping,
                        &raw,
                        include_nested_collections,
                    )?),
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

    /// `prepareAssociatedCollectionValue($coll, $includeNestedCollections)`.
    pub fn prepare_associated_collection_value(
        &self,
        mapping: &PhpArray,
        collection: &Value,
        include_nested_collections: bool,
    ) -> Result<PhpArray, Thrown> {
        let embedded = util::isset(mapping, "embedded");
        let mut data = PhpArray::new();
        for (key, value) in persistent_collection::elements_of(collection)?.iter() {
            let prepared = if embedded {
                self.prepare_embedded_document_value(mapping, value, include_nested_collections)?
            } else {
                self.prepare_referenced_document_value(mapping, value)?
            };
            data.insert(key.clone(), prepared);
        }
        let strategy = util::string(mapping, "strategy").unwrap_or_default();
        if class_metadata::is_list(&strategy) {
            data = PhpArray::list(data.values().cloned());
        }
        if strategy == class_metadata::STORAGE_STRATEGY_ADD_TO_SET {
            // `$addToSet` skips a value the array already has.
            let mut unique: Vec<Value> = Vec::new();
            for value in data.values() {
                if !unique.iter().any(|known| same_stored_value(known, value)) {
                    unique.push(value.clone());
                }
            }
            data = PhpArray::list(unique);
        }
        Ok(data)
    }
}

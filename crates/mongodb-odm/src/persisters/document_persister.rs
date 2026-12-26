//! `Doctrine\ODM\MongoDB\Persisters\DocumentPersister`.
//!
//! It reads and writes the documents of one class in its collection: inserts, upserts,
//! updates, deletes, loads, and the translation of queries from field
//! names and PHP values to database names and values.
//!
//! Sharding, query filters, `GridFS` buckets, versioning and locking are
//! not ported.
//!
//! Upstream: doctrine/mongodb-odm src/Persisters/DocumentPersister.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::EnumCase;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory;
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::ObjectId;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::WriteConcern;

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::{self, ClassMetadata, MANY};
use crate::persisters::persistence_builder::PersistenceBuilder;
use crate::unit_of_work::Hints;
use crate::{hydrator, mongodb_exception, types, util};

/// `DocumentPersister`.
#[derive(Debug)]
pub struct DocumentPersister {
    dm: Arc<DocumentManager>,
    class: Arc<ClassMetadata>,
    pb: PersistenceBuilder,
}

fn is_list_of_keys(value: &PhpArray, keys: &[&str]) -> bool {
    keys.iter().any(|k| value.contains_key(&Key::from(*k)))
}

/// `hasQueryOperators($value)`: a key starting with `$`.
fn has_query_operators(value: &PhpArray) -> bool {
    value
        .keys()
        .any(|k| matches!(k, Key::Str(s) if s.as_bytes().first() == Some(&b'$')))
}

/// `hasDBRefFields($value)`.
fn has_db_ref_fields(value: &PhpArray) -> bool {
    is_list_of_keys(value, &["$ref", "$id", "$db"])
}

impl DocumentPersister {
    /// `new DocumentPersister($pb, $dm, $evm, $uow, $hydratorFactory,
    /// $class)`.
    pub fn new(dm: Arc<DocumentManager>, class: Arc<ClassMetadata>) -> Self {
        let pb = PersistenceBuilder::new(dm.clone());
        Self { dm, class, pb }
    }

    /// `getClassMetadata()`.
    pub const fn get_class_metadata(&self) -> &Arc<ClassMetadata> {
        &self.class
    }

    fn collection(&self) -> Result<Collection, Thrown> {
        self.dm.get_document_collection(self.class.name())
    }

    /// `getWriteOptions($options)`: the default commit options, the class
    /// write concern, then `$options`; the deprecated `w` option becomes a
    /// `writeConcern`.
    fn write_options(&self, options: &PhpArray) -> Result<PhpArray, Thrown> {
        let mut result = self.dm.get_configuration().get_default_commit_options();
        let write_concern = self.class.read().write_concern.clone();
        if !write_concern.is_null() {
            result.insert(
                "writeConcern",
                WriteConcern::new(&write_concern, None, None)?.object(),
            );
        }
        for (key, value) in options.iter() {
            result.insert(key.clone(), value.clone());
        }
        if let Some(w) = result.remove(&Key::from("w")) {
            result.insert("writeConcern", WriteConcern::new(&w, None, None)?.object());
        }
        Ok(result)
    }

    /// `executeInserts($options)` for these documents.
    pub fn execute_inserts(&self, documents: &[Object], options: &PhpArray) -> Result<(), Thrown> {
        if documents.is_empty() {
            return Ok(());
        }
        let mut inserts = PhpArray::new();
        for document in documents {
            let _ = inserts.push(Value::Array(self.pb.prepare_insert_data(document)?));
        }
        self.collection()?
            .insert_many(&inserts, &self.write_options(options)?)?;
        Ok(())
    }

    /// `executeUpserts($options)` for these documents.
    pub fn execute_upserts(&self, documents: &[Object], options: &PhpArray) -> Result<(), Thrown> {
        let mut options = self.write_options(options)?;
        options.insert("upsert", Value::Bool(true));
        for document in documents {
            let criteria = self.get_query_for_document(document)?;
            let mut data = self.pb.prepare_upsert_data(document)?;
            for field in criteria.keys() {
                for operator in ["$set", "$inc", "$setOnInsert"] {
                    if let Some(Value::Array(values)) = data.get_mut(&Key::from(operator)) {
                        values.remove(field);
                    }
                }
            }
            for operator in ["$set", "$inc", "$setOnInsert"] {
                let key = Key::from(operator);
                if matches!(data.get(&key), Some(Value::Array(values)) if values.is_empty()) {
                    data.remove(&key);
                }
            }
            if data.is_empty() {
                let mut set = PhpArray::new();
                set.insert("_id", util::get(&criteria, "_id"));
                data.insert("$set", Value::Array(set));
            }
            self.collection()?.update_one(
                &Value::Array(criteria),
                &Value::Array(data),
                &options,
            )?;
        }
        Ok(())
    }

    /// `update($document, $options)`.
    pub fn update(&self, document: &Object, options: &PhpArray) -> Result<(), Thrown> {
        let mut update = self.pb.prepare_update_data(document)?;
        let query = self.get_query_for_document(document)?;
        let set = Key::from("$set");
        if let Some(Value::Array(values)) = update.get_mut(&set) {
            for field in query.keys() {
                values.remove(field);
            }
        }
        if matches!(update.get(&set), Some(Value::Array(values)) if values.is_empty()) {
            update.remove(&set);
        }
        if !update.is_empty() {
            self.collection()?.update_one(
                &Value::Array(query),
                &Value::Array(update),
                &self.write_options(options)?,
            )?;
        }
        Ok(())
    }

    /// `delete($document, $options)`.
    pub fn delete(&self, document: &Object, options: &PhpArray) -> Result<(), Thrown> {
        let query = self.get_query_for_document(document)?;
        self.collection()?
            .delete_one(&Value::Array(query), &self.write_options(options)?)?;
        Ok(())
    }

    /// `refresh($document)`.
    pub fn refresh(&self, document: &Object) -> Result<(), Thrown> {
        let query = self.get_query_for_document(document)?;
        let data = self
            .collection()?
            .find_one(&Value::Array(query), &PhpArray::new())?;
        let Value::Array(data) = data else {
            return Err(mongodb_exception::cannot_refresh_document());
        };
        let hydrated = hydrator::hydrate(&self.dm, document, &data, Hints::default())?;
        self.dm
            .get_unit_of_work()
            .set_original_document_data(document, hydrated);
        Ok(())
    }

    /// `exists($document)`.
    pub fn exists(&self, document: &Object) -> Result<bool, Thrown> {
        let id = self.class.get_identifier_object(document)?;
        let mut filter = PhpArray::new();
        filter.insert("_id", id);
        let mut options = PhpArray::new();
        options.insert(
            "projection",
            Value::Array(PhpArray::list([Value::from("_id")])),
        );
        Ok(!self
            .collection()?
            .find_one(&Value::Array(filter), &options)?
            .is_null())
    }

    fn get_query_for_document(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let id = self.dm.get_unit_of_work().get_document_identifier(document);
        let mut query = PhpArray::new();
        query.insert("_id", self.class.get_database_identifier_value(&id)?);
        Ok(query)
    }

    fn options(
        sort: Option<&PhpArray>,
        limit: Option<i64>,
        skip: Option<i64>,
        this: &Self,
    ) -> Result<PhpArray, Thrown> {
        let mut options = PhpArray::new();
        if let Some(sort) = sort {
            options.insert("sort", Value::Array(this.prepare_sort(sort)?));
        }
        if let Some(limit) = limit {
            options.insert("limit", Value::Int(limit));
        }
        if let Some(skip) = skip {
            options.insert("skip", Value::Int(skip));
        }
        Ok(options)
    }

    /// `load($criteria, $document, $hints, $lockMode, $sort)`.
    pub fn load(
        &self,
        criteria: &Value,
        document: Option<Object>,
        hints: Hints,
        sort: Option<&PhpArray>,
    ) -> Result<Option<Object>, Thrown> {
        let criteria = match criteria {
            Value::Array(criteria) => criteria.clone(),
            other => {
                let mut criteria = PhpArray::new();
                criteria.insert("_id", other.clone());
                criteria
            }
        };
        let criteria = self
            .add_discriminator_to_prepared_query(self.prepare_query_or_new_obj(&criteria, false)?);
        let options = Self::options(sort, None, None, self)?;
        let result = self
            .collection()?
            .find_one(&Value::Array(criteria), &options)?;
        let Value::Array(result) = result else {
            return Ok(None);
        };
        self.create_document(&result, document, hints).map(Some)
    }

    /// `loadAll($criteria, $sort, $limit, $skip)`: the documents.
    pub fn load_all(
        &self,
        criteria: &PhpArray,
        sort: Option<&PhpArray>,
        limit: Option<i64>,
        skip: Option<i64>,
    ) -> Result<Vec<Object>, Thrown> {
        let criteria = self
            .add_discriminator_to_prepared_query(self.prepare_query_or_new_obj(criteria, false)?);
        let options = Self::options(sort, limit, skip, self)?;
        let cursor = self.collection()?.find(&Value::Array(criteria), &options)?;
        let mut documents = Vec::new();
        for data in cursor.to_array()? {
            if let Value::Array(data) = data {
                documents.push(self.create_document(&data, None, Hints::default())?);
            }
        }
        Ok(documents)
    }

    /// `loadAll()` with a sort given as a mapping's `sort` (empty: none).
    pub fn load_all_raw(
        &self,
        criteria: &PhpArray,
        sort: &PhpArray,
        limit: Option<i64>,
        skip: Option<i64>,
    ) -> Result<Vec<Object>, Thrown> {
        let sort = (!sort.is_empty()).then_some(sort);
        self.load_all(criteria, sort, limit, skip)
    }

    fn create_document(
        &self,
        result: &PhpArray,
        document: Option<Object>,
        hints: Hints,
    ) -> Result<Object, Thrown> {
        let uow = self.dm.get_unit_of_work();
        let mut hints = hints;
        if let Some(document) = &document {
            hints.refresh = true;
            let id = self
                .class
                .get_php_identifier_value(&util::get(result, "_id"))?;
            uow.register_managed(document, &id, result.clone())?;
        }
        uow.get_or_create_document(self.class.name(), result, hints, document)
    }

    /// `getSortDirection($sort)`.
    fn sort_direction(sort: &Value) -> Result<Value, Thrown> {
        let text = util::to_string(sort)?
            .to_string_lossy()
            .to_ascii_lowercase();
        Ok(match text.as_str() {
            "desc" => Value::Int(-1),
            "asc" => Value::Int(1),
            _ => sort.clone(),
        })
    }

    /// `prepareSort($fields)`.
    pub fn prepare_sort(&self, fields: &PhpArray) -> Result<PhpArray, Thrown> {
        let mut sort = PhpArray::new();
        for (key, value) in fields.iter() {
            let name = self.prepare_field_name(&util::key_string(key))?;
            let value = if matches!(value, Value::Array(_)) {
                value.clone()
            } else {
                Self::sort_direction(value)?
            };
            sort.insert(name.as_str(), value);
        }
        Ok(sort)
    }

    /// `prepareFieldName($fieldName)`.
    pub fn prepare_field_name(&self, field_name: &str) -> Result<String, Thrown> {
        let prepared =
            self.prepare_query_element(field_name, &Value::Null, &self.class, false, false, "")?;
        Ok(prepared.into_iter().next().map_or_default(|(k, _)| k))
    }

    /// `addDiscriminatorToPreparedQuery($preparedQuery)`.
    pub fn add_discriminator_to_prepared_query(&self, mut query: PhpArray) -> PhpArray {
        let info = self.class.read().clone();
        let Some(field) = info.discriminator_field.clone() else {
            return query;
        };
        if util::isset(&query, &field) {
            return query;
        }
        let mut values: Vec<Value> = Vec::new();
        if let Some(value) = &info.discriminator_value {
            values.push(match value {
                Key::Int(i) => Value::Int(*i),
                Key::Str(s) => Value::String(s.clone()),
            });
        }
        for class_name in &info.sub_classes {
            if let Some((key, _)) = info.discriminator_map.iter().find(|(_, v)| {
                util::to_string(v).is_ok_and(|s| s.as_bytes() == class_name.as_bytes())
            }) {
                values.push(match key {
                    Key::Int(i) => Value::Int(*i),
                    Key::Str(s) => Value::String(s.clone()),
                });
            }
        }
        if let Some(default) = &info.default_discriminator_value
            && !default.is_empty()
            && values
                .iter()
                .any(|v| util::to_string(v).is_ok_and(|s| s.as_bytes() == default.as_bytes()))
        {
            values.push(Value::Null);
        }
        match values.len() {
            0 => {}
            1 => {
                query.insert(field.as_str(), values.remove(0));
            }
            _ => {
                let mut in_ = PhpArray::new();
                in_.insert("$in", Value::Array(PhpArray::list(values)));
                query.insert(field.as_str(), Value::Array(in_));
            }
        }
        query
    }

    /// `prepareQueryOrNewObj($query, $isNewObj)`.
    pub fn prepare_query_or_new_obj(
        &self,
        query: &PhpArray,
        is_new_obj: bool,
    ) -> Result<PhpArray, Thrown> {
        let mut prepared = PhpArray::new();
        for (field, value) in query.iter() {
            let field = util::key_string(field);
            if ["$and", "$or", "$nor"].contains(&field.as_str())
                && let Value::Array(list) = value
            {
                let mut items = PhpArray::new();
                for (k, v) in list.iter() {
                    let item = match v {
                        Value::Array(v) => {
                            Value::Array(self.prepare_query_or_new_obj(v, is_new_obj)?)
                        }
                        other => other.clone(),
                    };
                    items.insert(k.clone(), item);
                }
                prepared.insert(field.as_str(), Value::Array(items));
                continue;
            }
            if field.starts_with('$')
                && let Value::Array(inner) = value
            {
                prepared.insert(
                    field.as_str(),
                    Value::Array(self.prepare_query_or_new_obj(inner, is_new_obj)?),
                );
                continue;
            }
            for (key, value) in
                self.prepare_query_element(&field, value, &self.class, true, is_new_obj, "")?
            {
                prepared.insert(key.as_str(), value);
            }
        }
        Ok(prepared)
    }

    /// `convertToDatabaseValue($fieldName, $value, $class)`.
    fn convert_to_database_value(
        field_name: &str,
        value: &Value,
        class: Option<&ClassMetadata>,
    ) -> Result<Value, Thrown> {
        if let Value::Array(array) = value {
            let mut converted = PhpArray::new();
            for (k, v) in array.iter() {
                let skip = matches!(k, Key::Str(s) if [&b"$exists"[..], b"$type", b"$currentDate"].contains(&s.as_bytes()));
                converted.insert(
                    k.clone(),
                    if skip {
                        v.clone()
                    } else {
                        Self::convert_to_database_value(field_name, v, class)?
                    },
                );
            }
            return Ok(Value::Array(converted));
        }
        let mapping = class.and_then(|c| c.read().field_mapping(field_name).cloned());
        let Some(mapping) = mapping else {
            let value = backed_enum_value(value);
            return types::convert_php_to_database_value(&value);
        };
        if util::not_empty(&mapping, "reference") || util::not_empty(&mapping, "embedded") {
            return Ok(value.clone());
        }
        let type_name = util::string(&mapping, "type").unwrap_or_default();
        if !types::has_type(&type_name) {
            return Err(mongodb_exception::invalid_argument(format!(
                "Mapping type \"{type_name}\" does not exist"
            )));
        }
        let value = if util::isset(&mapping, "enumType") {
            backed_enum_value(value)
        } else {
            value.clone()
        };
        if type_name == types::COLLECTION || type_name == types::HASH {
            return Ok(value);
        }
        types::get_type(&type_name)?.convert_to_database_value(&value)
    }

    fn prepare_query_reference(
        &self,
        value: &Value,
        class: &ClassMetadata,
    ) -> Result<Value, Thrown> {
        match value {
            Value::Array(array) if has_query_operators(array) && !has_db_ref_fields(array) => {
                Ok(Value::Array(self.prepare_query_expression(array, class)?))
            }
            _ => class.get_database_identifier_value(value),
        }
    }

    fn identifier_of(class: &ClassMetadata, value: &Value) -> Result<Value, Thrown> {
        match value {
            Value::Object(object) if object.instance_of(class.name()) => {
                class.get_database_identifier_value(&class.get_identifier_value(object)?)
            }
            other => class.get_database_identifier_value(other),
        }
    }

    /// `prepareQueryExpression($expression, $class)`.
    fn prepare_query_expression(
        &self,
        expression: &PhpArray,
        class: &ClassMetadata,
    ) -> Result<PhpArray, Thrown> {
        let mut prepared = PhpArray::new();
        for (key, value) in expression.iter() {
            let name = util::key_string(key);
            let new = if ["$exists", "$type", "$mod", "$size"].contains(&name.as_str()) {
                value.clone()
            } else if ["$in", "$nin", "$all"].contains(&name.as_str())
                && let Value::Array(list) = value
            {
                let mut items = PhpArray::new();
                for (k, v) in list.iter() {
                    items.insert(k.clone(), Self::identifier_of(class, v)?);
                }
                Value::Array(items)
            } else if name == "$elemMatch"
                && let Value::Array(inner) = value
            {
                Value::Array(self.prepare_query_or_new_obj(inner, false)?)
            } else if name == "$not"
                && let Value::Array(inner) = value
            {
                Value::Array(self.prepare_query_expression(inner, class)?)
            } else {
                Self::identifier_of(class, value)?
            };
            prepared.insert(key.clone(), new);
        }
        Ok(prepared)
    }

    fn prepare_reference(
        &self,
        field_name: &str,
        value: &Object,
        mapping: &PhpArray,
        in_new_obj: bool,
    ) -> Result<Vec<(String, Value)>, Thrown> {
        let reference = self.dm.create_reference(value, mapping)?;
        let store_as = util::string(mapping, "storeAs").unwrap_or_default();
        if in_new_obj || store_as == class_metadata::REFERENCE_STORE_AS_ID {
            return Ok(vec![(field_name.to_owned(), reference)]);
        }
        if util::string(mapping, "type").as_deref() == Some(MANY) {
            let mut elem_match = PhpArray::new();
            elem_match.insert("$elemMatch", reference);
            return Ok(vec![(field_name.to_owned(), Value::Array(elem_match))]);
        }
        let Value::Array(reference) = reference else {
            return Ok(vec![(field_name.to_owned(), reference)]);
        };
        Ok(reference
            .iter()
            .map(|(k, v)| (format!("{field_name}.{}", util::key_string(k)), v.clone()))
            .collect())
    }

    /// `prepareQueryElement($originalFieldName, $value, $class,
    /// $prepareValue, $inNewObj, $fieldNamePrefix)`.
    #[expect(
        clippy::too_many_lines,
        reason = "one method upstream; kept in its order"
    )]
    #[expect(clippy::fn_params_excessive_bools, reason = "upstream's signature")]
    fn prepare_query_element(
        &self,
        original_field_name: &str,
        value: &Value,
        class: &ClassMetadata,
        prepare_value: bool,
        in_new_obj: bool,
        prefix: &str,
    ) -> Result<Vec<(String, Value)>, Thrown> {
        let field_name = format!("{prefix}{original_field_name}");
        let mapping = class.read().field_mapping(original_field_name).cloned();
        let is_identifier = class.identifier().as_deref() == Some(original_field_name);
        if (mapping.is_some() && is_identifier) || original_field_name == "_id" {
            let value = if prepare_value {
                self.prepare_query_reference(value, class)?
            } else {
                value.clone()
            };
            return Ok(vec![(format!("{prefix}_id"), value)]);
        }
        if let Some(mapping) = mapping {
            let field_name = format!(
                "{prefix}{}",
                util::string(&mapping, "name").unwrap_or_default()
            );
            if !prepare_value {
                return Ok(vec![(field_name, value.clone())]);
            }
            if util::not_empty(&mapping, "embedded")
                && let Value::Object(object) = value
                && matches!(
                    self.dm.get_metadata_factory().is_transient(object.class()),
                    Ok(false)
                )
            {
                return Ok(vec![(
                    field_name,
                    self.pb
                        .prepare_embedded_document_value(&mapping, value, false)?,
                )]);
            }
            if util::not_empty(&mapping, "reference")
                && let Value::Object(object) = value
                && object.downcast_ref::<ObjectId>().is_none()
                && let Ok(prepared) =
                    self.prepare_reference(&field_name, object, &mapping, in_new_obj)
            {
                return Ok(prepared);
            }
            let store_as = util::string(&mapping, "storeAs").unwrap_or_default();
            let empty = match value {
                Value::Null => true,
                Value::Array(a) => a.is_empty(),
                _ => false,
            };
            if !util::not_empty(&mapping, "reference")
                || store_as != class_metadata::REFERENCE_STORE_AS_ID
                || empty
            {
                return Ok(vec![(
                    field_name,
                    Self::convert_to_database_value(original_field_name, value, Some(class))?,
                )]);
            }
            let target = self.dm.get_class_metadata(
                &util::string(&mapping, "targetDocument").unwrap_or_default(),
            )?;
            return Ok(vec![(
                field_name,
                self.prepare_query_reference(value, &target)?,
            )]);
        }
        if !original_field_name.contains('.') {
            let value = if prepare_value {
                Self::convert_to_database_value(original_field_name, value, Some(class))?
            } else {
                value.clone()
            };
            return Ok(vec![(field_name, value)]);
        }
        let parts: Vec<&str> = original_field_name.splitn(4, '.').collect();
        let Some(mapping) = class.read().field_mapping(parts[0]).cloned() else {
            let value = if prepare_value {
                Self::convert_to_database_value(parts[0], value, Some(class))?
            } else {
                value.clone()
            };
            return Ok(vec![(field_name, value)]);
        };
        let name = util::string(&mapping, "name").unwrap_or_default();
        let field_name = format!("{prefix}{name}.{}", parts[1..].join("."));
        let type_name = util::string(&mapping, "type").unwrap_or_default();
        if type_name == types::HASH || type_name == types::RAW {
            return Ok(vec![(field_name, value.clone())]);
        }
        let target = if let Some(target) = util::string(&mapping, "targetDocument") {
            self.dm.get_class_metadata(&target)?
        } else if let Value::Object(object) = value
            && matches!(
                self.dm.get_metadata_factory().is_transient(object.class()),
                Ok(false)
            )
        {
            self.dm.get_class_metadata(object.class())?
        } else {
            let value = if prepare_value {
                Self::convert_to_database_value(parts[0], value, None)?
            } else {
                value.clone()
            };
            return Ok(vec![(field_name, value)]);
        };
        if !in_new_obj && util::not_empty(&mapping, "reference") {
            let (object_property, reference_prefix) = if parts[1] == "$" {
                (
                    parts.get(2).copied().unwrap_or_default(),
                    format!("{prefix}{name}.$"),
                )
            } else {
                (parts[1], format!("{prefix}{name}"))
            };
            if target.read().field_mapping(object_property).is_some()
                && target.identifier().as_deref() == Some(object_property)
            {
                let store_as = util::string(&mapping, "storeAs").unwrap_or_default();
                let field_name = hydrator::get_reference_field_name(&store_as, &reference_prefix);
                let value = if prepare_value {
                    self.prepare_query_reference(value, &target)?
                } else {
                    value.clone()
                };
                return Ok(vec![(field_name, value)]);
            }
            let value = if prepare_value {
                Self::convert_to_database_value(object_property, value, Some(&target))?
            } else {
                value.clone()
            };
            return Ok(vec![(field_name, value)]);
        }
        if type_name == MANY {
            let strategy = util::string(&mapping, "strategy").unwrap_or_default();
            let (new_prefix, new_field_name) = if in_new_obj || class_metadata::is_hash(&strategy) {
                if parts.len() == 2 {
                    let prepared = self.prepare_query_element(
                        &name,
                        value,
                        &target,
                        prepare_value,
                        in_new_obj,
                        prefix,
                    )?;
                    let (key, value) = prepared.into_iter().next().unwrap_or_default();
                    return Ok(vec![(format!("{key}.{}", parts[1]), value)]);
                }
                (
                    format!("{prefix}{name}.{}.", parts[1]),
                    parts[2..].join("."),
                )
            } else {
                (format!("{prefix}{name}."), parts[1..].join("."))
            };
            return self.prepare_query_element(
                &new_field_name,
                value,
                &target,
                prepare_value,
                in_new_obj,
                &new_prefix,
            );
        }
        self.prepare_query_element(
            &parts[1..].join("."),
            value,
            &target,
            prepare_value,
            in_new_obj,
            &format!("{prefix}{name}."),
        )
    }
}

/// `$value instanceof BackedEnum ? $value->value : $value`.
fn backed_enum_value(value: &Value) -> Value {
    if let Value::Object(object) = value
        && let Some(case) = object.downcast_ref::<EnumCase>()
        && let Some(backing) = case.value()
    {
        return backing.clone();
    }
    value.clone()
}

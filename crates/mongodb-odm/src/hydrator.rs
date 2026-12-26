//! `Doctrine\ODM\MongoDB\Hydrator\HydratorFactory`.
//!
//! It fills a document from the data MongoDB returned. Upstream generates one hydrator class per
//! document class; [`hydrate`] runs what the generated code does, field
//! by field.
//!
//! A reference is a lazy document, loaded on first use, as upstream's.
//! Collections are loaded here, eagerly (upstream's on first use).
//! `repositoryMethod` references are not ported (the field stays unset).
//!
//! Upstream: doctrine/mongodb-odm src/Hydrator/HydratorFactory.php src/Hydrator/HydratorInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::datetime::DateTime;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, php_array};

use crate::document_manager::DocumentManager;
use crate::event::{self, LifecycleEventArgs, PreLoadEventArgs};
use crate::mapping::class_metadata::{
    self, ClassMetadata, EMBED_MANY, EMBED_ONE, REFERENCE_MANY, REFERENCE_ONE,
};
use crate::object::{self, Call, DocumentObject};
use crate::persistent_collection::PersistentCollection;
use crate::unit_of_work::Hints;
use crate::{mongodb_exception, types, util};

/// `clone $return` for a date: a new `DateTime` at the same instant.
fn clone_date(value: &Value) -> Value {
    value
        .as_object()
        .and_then(|o| o.downcast_ref::<DateTime>())
        .map_or_else(|| value.clone(), |date| DateTime::object(date.get()))
}

/// `$hydrator->hydrate($document, $data, $hints)` with the preLoad and
/// postLoad events: returns the hydrated data (field => PHP value).
pub fn hydrate(
    dm: &Arc<DocumentManager>,
    document: &Object,
    data: &PhpArray,
    hints: Hints,
) -> Result<PhpArray, Thrown> {
    let metadata = dm.get_class_metadata(document.class())?;
    let mut data = data.clone();
    if metadata.has_lifecycle_callbacks(event::PRE_LOAD) {
        let args = PreLoadEventArgs::new(document.clone(), dm.clone(), data.clone());
        metadata.invoke_lifecycle_callbacks(event::PRE_LOAD, document, Some(&args))?;
        data = args.get_data();
    }
    let args = PreLoadEventArgs::new(document.clone(), dm.clone(), data.clone());
    dm.get_event_manager()
        .dispatch_event(event::PRE_LOAD, Some(&args))
        .map_err(event::listener_error)?;
    data = args.get_data();

    let also_load_methods = metadata.read().also_load_methods.clone();
    for (method, field_names) in also_load_methods {
        if let Some(field) = field_names.iter().find(|f| util::has(&data, f)) {
            let argument = [util::get(&data, field)];
            object::invoke(document, &method, Call::with(&argument))?;
        }
    }

    // Skip initialization to not load any object data
    if let Some(object) = DocumentObject::of(&**document) {
        object.mark_lazy_object_as_initialized();
    }

    let hydrated = hydrate_fields(dm, &metadata, document, &mut data, hints)?;

    let args = LifecycleEventArgs::new(document.clone(), dm.clone());
    if metadata.has_lifecycle_callbacks(event::POST_LOAD) {
        metadata.invoke_lifecycle_callbacks(event::POST_LOAD, document, Some(&args))?;
    }
    dm.get_event_manager()
        .dispatch_event(event::POST_LOAD, Some(&args))
        .map_err(event::listener_error)?;
    Ok(hydrated)
}

fn present(data: &PhpArray, name: &str, mapping: &PhpArray) -> bool {
    util::isset(data, name) || (util::not_empty(mapping, "nullable") && util::has(data, name))
}

#[expect(
    clippy::too_many_lines,
    reason = "the generated hydrator's cases, in upstream's order"
)]
fn hydrate_fields(
    dm: &Arc<DocumentManager>,
    class: &Arc<ClassMetadata>,
    document: &Object,
    data: &mut PhpArray,
    hints: Hints,
) -> Result<PhpArray, Thrown> {
    let mut hydrated = PhpArray::new();
    for (field_name, mapping) in class.field_mappings() {
        let name = util::string(&mapping, "name").unwrap_or_default();
        if let Value::Array(also_load) = util::get(&mapping, "alsoLoadFields") {
            for alias in also_load.values() {
                let alias = util::to_string(alias)?.to_string_lossy().into_owned();
                if !util::has(data, &name) && util::has(data, &alias) {
                    let value = util::get(data, &alias);
                    data.insert(name.as_str(), value);
                }
            }
        }
        let type_name = util::string(&mapping, "type").unwrap_or_default();
        let association = util::int(&mapping, "association");
        if type_name == types::DATE {
            if util::has(data, &name)
                && (!util::get(data, &name).is_null() || util::not_empty(&mapping, "nullable"))
            {
                let value = util::get(data, &name);
                let result = if value.is_null() {
                    Value::Null
                } else {
                    types::get_type(&type_name)?.closure_to_php(&value)?
                };
                class.set_field_value(document, &field_name, clone_date(&result))?;
                hydrated.insert(field_name.as_str(), result);
            }
            continue;
        }
        match association {
            None => {
                if present(data, &name, &mapping) {
                    let value = util::get(data, &name);
                    let result = if value.is_null() {
                        Value::Null
                    } else {
                        types::get_type(&type_name)?.closure_to_php(&value)?
                    };
                    class.set_field_value(document, &field_name, result.clone())?;
                    hydrated.insert(field_name.as_str(), result);
                }
            }
            Some(REFERENCE_ONE) if util::is_true(&mapping, "isOwningSide") => {
                if present(data, &name, &mapping) {
                    let mut result = util::get(data, &name);
                    if !result.is_null() {
                        let store_as = util::string(&mapping, "storeAs").unwrap_or_default();
                        if store_as != class_metadata::REFERENCE_STORE_AS_ID
                            && !matches!(result, Value::Array(_))
                        {
                            return Err(mongodb_exception::association_type_mismatch(
                                class.name(),
                                &name,
                                "array",
                                util::gettype(&result),
                            ));
                        }
                        let class_name = dm.get_class_name_for_association(&mapping, &result)?;
                        let identifier = get_reference_id(&result, &store_as);
                        let target = dm.get_class_metadata(&class_name)?;
                        let id = target.get_php_identifier_value(&identifier)?;
                        result = Value::Object(dm.get_reference(&class_name, &id)?);
                    }
                    class.set_field_value(document, &field_name, result.clone())?;
                    hydrated.insert(field_name.as_str(), result);
                }
            }
            Some(REFERENCE_ONE) => {
                if util::isset(&mapping, "repositoryMethod") {
                    continue;
                }
                let documents = load_inverse(dm, &mapping, data, Some(1))?;
                let result = documents
                    .into_iter()
                    .next()
                    .map_or(Value::Null, Value::Object);
                class.set_field_value(document, &field_name, result.clone())?;
                hydrated.insert(field_name.as_str(), result);
            }
            Some(REFERENCE_MANY | EMBED_MANY) => {
                let mongo_data = util::get(data, &name);
                let elements = match &mongo_data {
                    Value::Null => PhpArray::new(),
                    Value::Array(array) => {
                        if association == Some(EMBED_MANY) {
                            embedded_many(dm, &mapping, document, &name, array, hints)?
                        } else {
                            references(dm, &mapping, array)?
                        }
                    }
                    other => {
                        return Err(mongodb_exception::association_type_mismatch(
                            class.name(),
                            &name,
                            "array",
                            util::gettype(other),
                        ));
                    }
                };
                let elements = if association == Some(REFERENCE_MANY)
                    && util::is_true(&mapping, "isInverseSide")
                    && !util::isset(&mapping, "repositoryMethod")
                {
                    PhpArray::list(
                        load_inverse(dm, &mapping, data, util::int(&mapping, "limit"))?
                            .into_iter()
                            .map(Value::Object),
                    )
                } else {
                    elements
                };
                let collection = PersistentCollection::new(mapping.clone(), elements);
                collection.set_owner(document, mapping);
                let result = Value::Object(collection);
                class.set_field_value(document, &field_name, result.clone())?;
                hydrated.insert(field_name.as_str(), result);
            }
            Some(EMBED_ONE) => {
                if present(data, &name, &mapping) {
                    let mut result = util::get(data, &name);
                    if !result.is_null() {
                        let Value::Array(embedded) = &result else {
                            return Err(mongodb_exception::association_type_mismatch(
                                class.name(),
                                &name,
                                "array",
                                util::gettype(&result),
                            ));
                        };
                        result = Value::Object(embedded_document(
                            dm, &mapping, document, &name, embedded, hints,
                        )?);
                    }
                    class.set_field_value(document, &field_name, result.clone())?;
                    hydrated.insert(field_name.as_str(), result);
                }
            }
            Some(_) => {}
        }
    }
    Ok(hydrated)
}

/// `ClassMetadata::getReferenceId($reference, $storeAs)`.
pub fn get_reference_id(reference: &Value, store_as: &str) -> Value {
    match (store_as, reference) {
        (class_metadata::REFERENCE_STORE_AS_ID, _) => reference.clone(),
        (class_metadata::REFERENCE_STORE_AS_REF, Value::Array(array)) => util::get(array, "id"),
        (_, Value::Array(array)) => util::get(array, "$id"),
        _ => Value::Null,
    }
}

/// `ClassMetadata::getReferenceFieldName($storeAs, $pathPrefix)`.
pub fn get_reference_field_name(store_as: &str, path_prefix: &str) -> String {
    match store_as {
        class_metadata::REFERENCE_STORE_AS_ID if !path_prefix.is_empty() => path_prefix.to_owned(),
        class_metadata::REFERENCE_STORE_AS_ID => "_id".to_owned(),
        class_metadata::REFERENCE_STORE_AS_REF => format!("{path_prefix}.id"),
        _ => format!("{path_prefix}.$id"),
    }
}

fn embedded_document(
    dm: &Arc<DocumentManager>,
    mapping: &PhpArray,
    parent: &Object,
    path: &str,
    data: &PhpArray,
    hints: Hints,
) -> Result<Object, Thrown> {
    let class_name = dm.get_class_name_for_association(mapping, &Value::Array(data.clone()))?;
    let embedded_metadata = dm.get_class_metadata(&class_name)?;
    let document = embedded_metadata.new_instance()?;
    let uow = dm.get_unit_of_work();
    uow.set_parent_association(&document, mapping.clone(), Some(parent.clone()), path);
    let embedded_data = hydrate(dm, &document, data, hints)?;
    let embedded_id = embedded_metadata
        .identifier()
        .map_or_default(|identifier| util::get(&embedded_data, &identifier));
    if !hints.read_only {
        uow.register_managed(&document, &embedded_id, embedded_data)?;
    }
    Ok(document)
}

fn embedded_many(
    dm: &Arc<DocumentManager>,
    mapping: &PhpArray,
    parent: &Object,
    name: &str,
    data: &PhpArray,
    hints: Hints,
) -> Result<PhpArray, Thrown> {
    let strategy = util::string(mapping, "strategy").unwrap_or_default();
    let list = class_metadata::is_list(&strategy);
    let mut elements = PhpArray::new();
    for (key, value) in data.iter() {
        let Value::Array(embedded) = value else {
            continue;
        };
        let path = format!("{name}.{}", util::key_string(key));
        let document = embedded_document(dm, mapping, parent, &path, embedded, hints)?;
        if list {
            let _ = elements.push(Value::Object(document));
        } else {
            elements.insert(key.clone(), Value::Object(document));
        }
    }
    Ok(elements)
}

/// `loadReferenceManyCollectionOwningSide($collection)`: the references of
/// the document in their stored order, or sorted by the server when the
/// mapping has a `sort`. Those that are not loaded yet are loaded with one
/// query per class; a missing document stays lazy.
fn references(
    dm: &Arc<DocumentManager>,
    mapping: &PhpArray,
    data: &PhpArray,
) -> Result<PhpArray, Thrown> {
    let strategy = util::string(mapping, "strategy").unwrap_or_default();
    let list = class_metadata::is_list(&strategy);
    let store_as = util::string(mapping, "storeAs").unwrap_or_default();
    if util::not_empty(mapping, "sort") {
        return sorted_references(dm, mapping, data, &store_as);
    }
    let mut elements = PhpArray::new();
    let mut grouped_ids: Vec<(String, Vec<Value>)> = Vec::new();
    for (key, reference) in data.iter() {
        let class_name = dm.get_class_name_for_association(mapping, reference)?;
        let target = dm.get_class_metadata(&class_name)?;
        let identifier = get_reference_id(reference, &store_as);
        let id = target.get_php_identifier_value(&identifier)?;
        let document = Value::Object(dm.get_reference(&class_name, &id)?);
        if dm.is_uninitialized_object(&document) {
            group_id(&mut grouped_ids, class_name, identifier);
        }
        if list {
            let _ = elements.push(document);
        } else {
            elements.insert(key.clone(), document);
        }
    }
    let uow = dm.get_unit_of_work();
    for (class_name, ids) in grouped_ids {
        let class = dm.get_class_metadata(&class_name)?;
        let criteria = uow
            .get_document_persister(&class_name)?
            .prepare_query_or_new_obj(&ids_criteria(mapping, ids), false)?;
        let mut options = PhpArray::new();
        for option in ["limit", "skip"] {
            if let Some(value) = util::int(mapping, option) {
                options.insert(option, Value::Int(value));
            }
        }
        let cursor = dm
            .get_document_collection(&class_name)?
            .find(&Value::Array(criteria), &options)?;
        for document_data in cursor.to_array()? {
            let Value::Array(document_data) = document_data else {
                continue;
            };
            let document = uow.get_by_id(&util::get(&document_data, "_id"), &class)?;
            if uow.is_uninitialized_object(&Value::Object(document.clone())) {
                let hydrated = hydrate(dm, &document, &document_data, Hints::default())?;
                uow.set_original_document_data(&document, hydrated);
            }
        }
    }
    Ok(elements)
}

/// `$groupedIds[$className][] = $identifier`.
fn group_id(grouped_ids: &mut Vec<(String, Vec<Value>)>, class_name: String, id: Value) {
    match grouped_ids
        .iter_mut()
        .find(|(class, _)| *class == class_name)
    {
        Some((_, ids)) => ids.push(id),
        None => grouped_ids.push((class_name, vec![id])),
    }
}

/// `['_id' => ['$in' => $ids]]` with the mapping's `criteria`.
fn ids_criteria(mapping: &PhpArray, ids: Vec<Value>) -> PhpArray {
    let mut criteria = php_array! { "_id" => php_array! { "$in" => PhpArray::list(ids) } };
    for (key, value) in util::array(mapping, "criteria").iter() {
        criteria.insert(key.clone(), value.clone());
    }
    criteria
}

/// The referenced documents of each class, found with the mapping's
/// `criteria`, `sort`, `limit` and `skip`.
fn sorted_references(
    dm: &Arc<DocumentManager>,
    mapping: &PhpArray,
    data: &PhpArray,
    store_as: &str,
) -> Result<PhpArray, Thrown> {
    let mut grouped_ids: Vec<(String, Vec<Value>)> = Vec::new();
    for reference in data.values() {
        let class_name = dm.get_class_name_for_association(mapping, reference)?;
        group_id(
            &mut grouped_ids,
            class_name,
            get_reference_id(reference, store_as),
        );
    }
    let sort = util::array(mapping, "sort");
    let mut documents = Vec::new();
    for (class_name, ids) in grouped_ids {
        let criteria = ids_criteria(mapping, ids);
        documents.extend(
            dm.get_unit_of_work()
                .get_document_persister(&class_name)?
                .load_all_raw(
                    &criteria,
                    &sort,
                    util::int(mapping, "limit"),
                    util::int(mapping, "skip"),
                )?,
        );
    }
    Ok(PhpArray::list(documents.into_iter().map(Value::Object)))
}

/// The documents of an inverse reference: those whose `mappedBy` field
/// references this document.
fn load_inverse(
    dm: &Arc<DocumentManager>,
    mapping: &PhpArray,
    data: &PhpArray,
    limit: Option<i64>,
) -> Result<Vec<Object>, Thrown> {
    let Some(target_document) = util::string(mapping, "targetDocument") else {
        return Ok(Vec::new());
    };
    let Some(mapped_by) = util::string(mapping, "mappedBy") else {
        return Ok(Vec::new());
    };
    let target = dm.get_class_metadata(&target_document)?;
    let mapped_by_mapping = target.get_field_mapping(&mapped_by)?;
    let store_as = util::string(&mapped_by_mapping, "storeAs").unwrap_or_default();
    let field = get_reference_field_name(&store_as, &mapped_by);
    let mut criteria = PhpArray::new();
    criteria.insert(field.as_str(), util::get(data, "_id"));
    for (key, value) in util::array(mapping, "criteria").iter() {
        criteria.insert(key.clone(), value.clone());
    }
    let sort = util::array(mapping, "sort");
    let skip = util::int(mapping, "skip");
    let persister = dm
        .get_unit_of_work()
        .get_document_persister(&target_document)?;
    persister.load_all_raw(&criteria, &sort, limit, skip)
}

/// A key of the hydrated data.
pub fn key(name: &str) -> Key {
    Key::from(name)
}

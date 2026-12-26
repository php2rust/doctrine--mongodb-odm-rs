//! `Doctrine\ODM\MongoDB\Hydrator\HydratorFactory`.
//!
//! It fills a document from the data MongoDB returned. Upstream generates one hydrator class per
//! document class; [`hydrate`] runs what the generated code does, field
//! by field.
//!
//! A reference is a lazy document, loaded on first use, and so is a
//! collection.
//!
//! Upstream: doctrine/mongodb-odm src/Hydrator/HydratorFactory.php src/Hydrator/HydratorInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::datetime::DateTime;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};

use crate::document_manager::DocumentManager;
use crate::event::{self, LifecycleEventArgs, PreLoadEventArgs};
use crate::mapping::class_metadata::{
    self, ClassMetadata, EMBED_MANY, EMBED_ONE, REFERENCE_MANY, REFERENCE_ONE,
};
use crate::object::{self, Call, DocumentObject};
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
    hints: &Hints,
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
    hints: &Hints,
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
                let result = inverse_document(dm, &mapping, document, data)?;
                class.set_field_value(document, &field_name, result.clone())?;
                hydrated.insert(field_name.as_str(), result);
            }
            Some(REFERENCE_MANY | EMBED_MANY) => {
                let mongo_data = match util::get(data, &name) {
                    Value::Null => PhpArray::new(),
                    Value::Array(array) => array,
                    other => {
                        return Err(mongodb_exception::association_type_mismatch(
                            class.name(),
                            &name,
                            "array",
                            util::gettype(&other),
                        ));
                    }
                };
                let collection = dm
                    .get_configuration()
                    .get_persistent_collection_factory()
                    .create(dm, &mapping, None)?;
                collection.set_hints(hints.clone());
                collection.set_owner(document, mapping);
                collection.set_initialized(false);
                collection.set_mongo_data(mongo_data);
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

/// An embedded document with its parent association, managed unless the hints
/// say read only.
pub(crate) fn embedded_document(
    dm: &Arc<DocumentManager>,
    mapping: &PhpArray,
    parent: &Object,
    path: &str,
    data: &PhpArray,
    hints: &Hints,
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

/// The document of an inverse `ReferenceOne`: what the repository method
/// returns, or the one whose `mappedBy` field references this document.
fn inverse_document(
    dm: &Arc<DocumentManager>,
    mapping: &PhpArray,
    document: &Object,
    data: &PhpArray,
) -> Result<Value, Thrown> {
    let target_document = util::string(mapping, "targetDocument").unwrap_or_default();
    if let Some(method) = util::string(mapping, "repositoryMethod").filter(|name| !name.is_empty())
    {
        return dm
            .get_repository(&target_document)?
            .call(&method, &[Value::Object(document.clone())]);
    }
    let mapped_by = util::string(mapping, "mappedBy").unwrap_or_default();
    let target = dm.get_class_metadata(&target_document)?;
    let store_as =
        util::string(&target.get_field_mapping(&mapped_by)?, "storeAs").unwrap_or_default();
    let mut criteria = PhpArray::new();
    criteria.insert(
        get_reference_field_name(&store_as, &mapped_by).as_str(),
        util::get(data, "_id"),
    );
    let criteria = PhpArray::merge(&[&criteria, &util::array(mapping, "criteria")]);
    let sort = util::array(mapping, "sort");
    Ok(dm
        .get_unit_of_work()
        .get_document_persister(&target_document)?
        .load(
            &Value::Array(criteria),
            None,
            &Hints::default(),
            Some(&sort),
        )?
        .map_or(Value::Null, Value::Object))
}

/// A key of the hydrated data.
pub fn key(name: &str) -> Key {
    Key::from(name)
}

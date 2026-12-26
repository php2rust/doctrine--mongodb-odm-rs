//! `CollectionPersister`: it writes the persistent collections that
//! changed, with the operators of their strategies.
//!
//! Upstream: doctrine/mongodb-odm src/Persisters/CollectionPersister.php

#![expect(clippy::disallowed_types, reason = "the document manager is shared")]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, php_array};

use super::persistence_builder::PersistenceBuilder;
use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::{
    self, STORAGE_STRATEGY_ADD_TO_SET, STORAGE_STRATEGY_PUSH_ALL, STORAGE_STRATEGY_SET,
    STORAGE_STRATEGY_SET_ARRAY,
};
use crate::persistent_collection::PersistentCollection;
use crate::{mongodb_exception, util};

/// `CollectionPersister`.
#[derive(Debug, Clone)]
pub struct CollectionPersister {
    dm: Arc<DocumentManager>,
    pb: PersistenceBuilder,
}

/// Property path => a value for it, in order.
type ByPath<T> = Vec<(String, T)>;

fn put<T>(map: &mut ByPath<T>, path: String, value: T) {
    match map.iter_mut().find(|(known, _)| *known == path) {
        Some((_, old)) => *old = value,
        None => map.push((path, value)),
    }
}

fn unexpected(message: String) -> Thrown {
    Thrown::new("UnexpectedValueException", message, 0)
}

fn mapping_of(collection: &Object) -> PhpArray {
    PersistentCollection::from_object(collection).map_or_default(PersistentCollection::get_mapping)
}

fn strategy_of(mapping: &PhpArray) -> String {
    util::string(mapping, "strategy").unwrap_or_default()
}

/// `excludeSubPaths($paths)`: the paths, sorted, without those below
/// another one. MongoDB refuses an update of a path and of a path below it.
fn exclude_sub_paths(mut paths: Vec<String>) -> Vec<String> {
    paths.sort_unstable();
    let mut unique: Vec<String> = Vec::new();
    for path in paths {
        let below = unique.last().is_some_and(|last| {
            path == *last
                || path
                    .strip_prefix(last.as_str())
                    .is_some_and(|rest| rest.starts_with('.'))
        });
        if !below {
            unique.push(path);
        }
    }
    unique
}

fn paths_of<T>(map: &ByPath<T>) -> Vec<String> {
    map.iter().map(|(path, _)| path.clone()).collect()
}

impl CollectionPersister {
    /// `new CollectionPersister($dm, $pb, $uow)`.
    pub fn new(dm: &Arc<DocumentManager>) -> Self {
        Self {
            dm: dm.clone(),
            pb: PersistenceBuilder::new(dm),
        }
    }

    /// `delete($parent, $collections, $options)`: removes the fields of
    /// these collections, or makes them empty arrays.
    ///
    /// # Errors
    ///
    /// `UnexpectedValueException` for a collection with an atomic strategy;
    /// what the driver throws.
    pub fn delete(
        &self,
        parent: &Object,
        collections: &[Object],
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let mut unset_paths = Vec::new();
        let mut store_empty_array = PhpArray::new();
        for collection in collections {
            let mapping = mapping_of(collection);
            if util::is_true(&mapping, "isInverseSide") {
                continue; // ignore inverse side
            }
            let strategy = strategy_of(&mapping);
            if class_metadata::is_atomic(&strategy) {
                return Err(unexpected(format!(
                    "{strategy} delete collection strategy should have been handled by DocumentPersister. Please report a bug in issue tracker"
                )));
            }
            let path = self.get_path(collection);
            if util::is_true(&mapping, "storeEmptyArray") {
                store_empty_array.insert(path.as_str(), Value::Array(PhpArray::new()));
            } else {
                unset_paths.push(path);
            }
        }
        if unset_paths.is_empty() && store_empty_array.is_empty() {
            return Ok(());
        }
        let mut query = PhpArray::new();
        if !unset_paths.is_empty() {
            let mut unset = PhpArray::new();
            for path in exclude_sub_paths(unset_paths) {
                unset.insert(path.as_str(), Value::Bool(true));
            }
            query.insert("$unset", Value::Array(unset));
        }
        if !store_empty_array.is_empty() {
            query.insert("$set", Value::Array(store_empty_array));
        }
        self.execute_query(parent, query, options)
    }

    /// `update($parent, $collections, $options)`: writes these collections,
    /// with their strategies.
    ///
    /// # Errors
    ///
    /// `UnexpectedValueException` for a collection with an atomic or an
    /// unknown strategy; what the driver throws.
    pub fn update(
        &self,
        parent: &Object,
        collections: &[Object],
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let mut set = Vec::new();
        let mut add_or_push = Vec::new();
        for collection in collections {
            let mapping = mapping_of(collection);
            if util::is_true(&mapping, "isInverseSide") {
                continue; // ignore inverse side
            }
            let strategy = strategy_of(&mapping);
            match strategy.as_str() {
                strategy if class_metadata::is_atomic(strategy) => {
                    return Err(unexpected(format!(
                        "{strategy} update collection strategy should have been handled by DocumentPersister. Please report a bug in issue tracker"
                    )));
                }
                STORAGE_STRATEGY_SET | STORAGE_STRATEGY_SET_ARRAY => set.push(collection.clone()),
                STORAGE_STRATEGY_ADD_TO_SET | STORAGE_STRATEGY_PUSH_ALL => {
                    add_or_push.push(collection.clone());
                }
                other => {
                    return Err(unexpected(format!(
                        "Unsupported collection strategy: {other}"
                    )));
                }
            }
        }
        if !set.is_empty() {
            self.set_collections(parent, &set, options)?;
        }
        if add_or_push.is_empty() {
            return Ok(());
        }
        self.delete_elements(parent, &add_or_push, options)?;
        self.insert_elements(parent, &add_or_push, options)
    }

    /// `setCollections()`: the whole array with `$set`.
    fn set_collections(
        &self,
        parent: &Object,
        collections: &[Object],
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let mut by_path = ByPath::new();
        for collection in collections {
            put(&mut by_path, self.get_path(collection), collection);
        }
        let paths = exclude_sub_paths(paths_of(&by_path));
        by_path.retain(|(path, _)| paths.contains(path));
        let mut payload = PhpArray::new();
        for (path, collection) in by_path {
            if let Some(persistent) = PersistentCollection::from_object(collection) {
                persistent.initialize()?;
            }
            let include = class_metadata::uses_set(&strategy_of(&mapping_of(collection)));
            payload.insert(
                path.as_str(),
                Value::Array(
                    self.pb
                        .prepare_associated_collection_value(collection, include)?,
                ),
            );
        }
        if payload.is_empty() {
            return Ok(());
        }
        self.execute_query(parent, php_array! { "$set" => payload }, options)
    }

    /// The differences of the collections that are still scheduled for an
    /// update, by property path.
    fn differences<'c>(
        &self,
        collections: &'c [Object],
        difference: fn(&PersistentCollection) -> Result<PhpArray, Thrown>,
    ) -> Result<ByPath<(&'c Object, PhpArray)>, Thrown> {
        let uow = self.dm.get_unit_of_work();
        let mut by_path = ByPath::new();
        for collection in collections {
            let Some(persistent) = PersistentCollection::from_object(collection) else {
                continue;
            };
            persistent.initialize()?;
            if !uow.is_collection_scheduled_for_update(&Value::Object(collection.clone())) {
                continue;
            }
            let elements = difference(persistent)?;
            if elements.is_empty() {
                continue;
            }
            put(
                &mut by_path,
                self.get_path(collection),
                (collection, elements),
            );
        }
        Ok(by_path)
    }

    /// `deleteElements()`: `$unset` makes the removed elements `null`, then
    /// `$pull` removes these.
    fn delete_elements(
        &self,
        parent: &Object,
        collections: &[Object],
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let differences = self.differences(collections, PersistentCollection::get_delete_diff)?;
        let paths = exclude_sub_paths(paths_of(&differences));
        let mut unset = PhpArray::new();
        let mut pull = PhpArray::new();
        for (path, (_, elements)) in &differences {
            if !paths.contains(path) {
                continue;
            }
            for key in elements.keys() {
                unset.insert(
                    format!("{path}.{}", util::key_string(key)),
                    Value::Bool(true),
                );
            }
            pull.insert(path.as_str(), Value::Null);
        }
        if !unset.is_empty() {
            self.execute_query(parent, php_array! { "$unset" => unset }, options)?;
        }
        if pull.is_empty() {
            return Ok(());
        }
        self.execute_query(parent, php_array! { "$pull" => pull }, options)
    }

    /// `insertElements()`: `$push` or `$addToSet` with the new elements.
    fn insert_elements(
        &self,
        parent: &Object,
        collections: &[Object],
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let differences = self.differences(collections, PersistentCollection::get_insert_diff)?;
        let (add, push): (Vec<_>, Vec<_>) =
            differences.into_iter().partition(|(_, (collection, _))| {
                strategy_of(&mapping_of(collection)) == STORAGE_STRATEGY_ADD_TO_SET
            });
        if !push.is_empty() {
            self.push_all_collections(parent, &push, options)?;
        }
        if add.is_empty() {
            return Ok(());
        }
        self.add_to_set_collections(parent, &add, options)
    }

    /// `pushAllCollections()`: the collections that do not overlap with one
    /// query, then one for each of the others.
    fn push_all_collections(
        &self,
        parent: &Object,
        collections: &ByPath<(&Object, PhpArray)>,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let paths = exclude_sub_paths(paths_of(collections));
        let payload = self.payload(collections, &paths)?;
        if !payload.is_empty() {
            self.execute_query(parent, php_array! { "$push" => payload }, options)?;
        }
        for (path, (collection, elements)) in collections {
            if paths.contains(path) {
                continue;
            }
            let mut payload = PhpArray::new();
            payload.insert(path.as_str(), self.each(collection, elements)?);
            self.execute_query(parent, php_array! { "$push" => payload }, options)?;
        }
        Ok(())
    }

    fn add_to_set_collections(
        &self,
        parent: &Object,
        collections: &ByPath<(&Object, PhpArray)>,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let paths = exclude_sub_paths(paths_of(collections));
        let payload = self.payload(collections, &paths)?;
        if payload.is_empty() {
            return Ok(());
        }
        self.execute_query(parent, php_array! { "$addToSet" => payload }, options)
    }

    fn payload(
        &self,
        collections: &ByPath<(&Object, PhpArray)>,
        paths: &[String],
    ) -> Result<PhpArray, Thrown> {
        let mut payload = PhpArray::new();
        for (path, (collection, elements)) in collections {
            if paths.contains(path) {
                payload.insert(path.as_str(), self.each(collection, elements)?);
            }
        }
        Ok(payload)
    }

    /// `['$each' => $value]` with the prepared elements.
    fn each(&self, collection: &Object, elements: &PhpArray) -> Result<Value, Thrown> {
        let mapping = mapping_of(collection);
        let embedded = util::isset(&mapping, "embedded");
        let values = elements
            .values()
            .map(|value| {
                if embedded {
                    self.pb
                        .prepare_embedded_document_value(&mapping, value, false)
                } else {
                    self.pb.prepare_referenced_document_value(&mapping, value)
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Value::Array(
            php_array! { "$each" => PhpArray::list(values) },
        ))
    }

    /// `getPathAndParent($coll)`: the path of the field in the topmost
    /// document.
    fn get_path(&self, collection: &Object) -> String {
        let uow = self.dm.get_unit_of_work();
        let mut fields = Vec::new();
        let mut parent =
            PersistentCollection::from_object(collection).and_then(PersistentCollection::get_owner);
        while let Some((mapping, owner, field)) = parent
            .as_ref()
            .and_then(|parent| uow.get_parent_association(parent))
        {
            if util::isset(&mapping, "reference") {
                break;
            }
            parent = owner;
            fields.push(field);
        }
        fields.reverse();
        fields.push(util::string(&mapping_of(collection), "name").unwrap_or_default());
        fields.join(".")
    }

    /// `executeQuery($document, $newObj, $options)`.
    fn execute_query(
        &self,
        document: &Object,
        new_obj: PhpArray,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let class = self.dm.get_class_metadata(document.class())?;
        let id = class.get_database_identifier_value(
            &self.dm.get_unit_of_work().get_document_identifier(document),
        )?;
        let mut query = php_array! { "_id" => id };
        let version = {
            let info = class.read();
            info.version_field.clone().filter(|_| info.is_versioned)
        };
        if let Some(field) = &version {
            let name = util::string(&class.get_field_mapping(field)?, "name").unwrap_or_default();
            query.insert(name.as_str(), class.accessor_value(document, field)?);
        }
        let result = self
            .dm
            .get_document_collection(document.class())?
            .update_one(&Value::Array(query), &Value::Array(new_obj), options)?;
        if version.is_some() && result.matched_count()? == 0 {
            return Err(mongodb_exception::lock_failed(Some(document)));
        }
        Ok(())
    }
}

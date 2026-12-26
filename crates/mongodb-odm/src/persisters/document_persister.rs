//! `Doctrine\ODM\MongoDB\Persisters\DocumentPersister`.
//!
//! It reads and writes the documents of one class in its collection: inserts, upserts,
//! updates, deletes, loads, and the translation of queries from field
//! names and PHP values to database names and values.
//!
//! Upstream: doctrine/mongodb-odm src/Persisters/DocumentPersister.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::sync::{Arc, Mutex, Weak};

use php2rs_compatibility_tools::value::object::{EnumCase, StdClass};
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory;
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::ObjectId;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::{Session, WriteConcern};

use crate::document_manager::DocumentManager;
use crate::iterator::{
    CachingIterator, HydratingIterator, PrimingIterator, ResultIterator, result_iterator,
};
use crate::mapping::class_metadata::{
    self, ClassMetadata, EMBED_MANY, MANY, REFERENCE_MANY, REFERENCE_ONE,
};
use crate::mongodb_exception::MAPPING_EXCEPTION;
use crate::persistent_collection::{PersistentCollection, exception};
use crate::persisters::persistence_builder::PersistenceBuilder;
use crate::poison::IgnorePoison as _;
use crate::query::{Builder, CriteriaMerger, Primers, Query, ReferencePrimer};
use crate::types::TypeRef;
use crate::unit_of_work::Hints;
use crate::{deprecation, hydrator, lock_mode, mongodb_exception, types, util};

/// `DocumentPersister`.
#[derive(Debug)]
pub struct DocumentPersister {
    dm: Weak<DocumentManager>,
    class: Arc<ClassMetadata>,
    pb: PersistenceBuilder,
    /// The collection that replaces the one of the document manager.
    collection: Mutex<Option<Collection>>,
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
    pub fn new(dm: &Arc<DocumentManager>, class: Arc<ClassMetadata>) -> Self {
        Self {
            dm: Arc::downgrade(dm),
            class,
            pb: PersistenceBuilder::new(dm),
            collection: Mutex::new(None),
        }
    }

    fn dm(&self) -> Result<Arc<DocumentManager>, Thrown> {
        self.dm
            .upgrade()
            .ok_or_else(mongodb_exception::document_manager_closed)
    }

    /// `getClassMetadata()`.
    pub const fn get_class_metadata(&self) -> &Arc<ClassMetadata> {
        &self.class
    }

    fn collection(&self) -> Result<Collection, Thrown> {
        if let Some(collection) = &*self.collection.lock().ignore_poison() {
            return Ok(collection.clone());
        }
        self.dm()?.get_document_collection(self.class.name())
    }

    /// Makes the persister work on another collection than the document
    /// manager's.
    pub fn set_collection(&self, collection: Collection) {
        *self.collection.lock().ignore_poison() = Some(collection);
    }

    /// `getWriteOptions($options)`: the default commit options, the class
    /// write concern, then `$options`; the deprecated `w` option becomes a
    /// `writeConcern`.
    fn write_options(&self, options: &PhpArray) -> Result<PhpArray, Thrown> {
        let dm = self.dm()?;
        let mut result = dm.get_configuration().get_default_commit_options();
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
            deprecation::trigger(
                "2.2",
                "The \"w\" option as commit option is deprecated, please pass \"MongoDB\\Driver\\WriteConcern\" object in \"writeConcern\" option.",
            )?;
            result.insert("writeConcern", WriteConcern::new(&w, None, None)?.object());
        }
        let in_transaction = util::get(options, "session")
            .as_object()
            .and_then(|session| session.downcast_ref::<Session>())
            .is_some_and(Session::is_in_transaction);
        if in_transaction {
            return Ok(dm.get_unit_of_work().strip_transaction_options(&result));
        }
        Ok(result)
    }

    /// The name of the version field in the database, and its type.
    #[expect(
        clippy::significant_drop_tightening,
        reason = "what the guard gives is used to the end"
    )]
    fn versioning(&self) -> Result<Option<Versioning>, Thrown> {
        let info = self.class.read();
        let Some(field) = info.version_field.clone().filter(|_| info.is_versioned) else {
            return Ok(None);
        };
        let mapping = info.get_field_mapping(&field)?;
        Ok(Some(Versioning {
            name: util::string(mapping, "name").unwrap_or_default(),
            r#type: types::get_type(&util::string(mapping, "type").unwrap_or_default())?,
            field,
        }))
    }

    /// The lock field and its name in the database.
    fn lock_field(&self) -> Result<Option<(String, String)>, Thrown> {
        let info = self.class.read();
        let Some(field) = info.lock_field.clone().filter(|_| info.is_lockable) else {
            return Ok(None);
        };
        let name = util::string(info.get_field_mapping(&field)?, "name").unwrap_or_default();
        drop(info);
        Ok(Some((field, name)))
    }

    /// The version of a document to insert: the first one when it has none.
    /// Returned as the name in the database and the value.
    fn initial_version(&self, document: &Object) -> Result<Option<(String, Value)>, Thrown> {
        let Some(versioning) = self.versioning()? else {
            return Ok(None);
        };
        let mut next = self.class.accessor_value(document, &versioning.field)?;
        if next.is_null() {
            next = versioning.next(&Value::Null)?;
            self.class
                .set_accessor_value(document, &versioning.field, next.clone())?;
        }
        let value = versioning.r#type.convert_to_database_value(&next)?;
        Ok(Some((versioning.name, value)))
    }

    /// `handleCollections($document, $options)`: the scheduled collections
    /// of the document, those to delete first.
    fn handle_collections(&self, document: &Object, options: &PhpArray) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let scheduled = |test: &dyn Fn(&Value) -> bool| {
            uow.get_scheduled_collections(document)
                .into_iter()
                .filter(|collection| test(&Value::Object(collection.clone())))
                .collect::<Vec<_>>()
        };
        // Collection deletions (deletions of complete collections)
        let deletions =
            scheduled(&|collection| uow.is_collection_scheduled_for_deletion(collection));
        if !deletions.is_empty() {
            uow.get_collection_persister()?
                .delete(document, &deletions, options)?;
        }
        // Collection updates (deleteRows, updateRows, insertRows)
        let updates = scheduled(&|collection| uow.is_collection_scheduled_for_update(collection));
        if updates.is_empty() {
            return Ok(());
        }
        uow.get_collection_persister()?
            .update(document, &updates, options)
    }

    /// `executeInserts($options)` for these documents.
    pub fn execute_inserts(&self, documents: &[Object], options: &PhpArray) -> Result<(), Thrown> {
        if documents.is_empty() {
            return Ok(());
        }
        let mut inserts = PhpArray::new();
        for document in documents {
            let mut data = self.pb.prepare_insert_data(document)?;
            // Set the initial version for each insert
            if let Some((name, version)) = self.initial_version(document)? {
                data.insert(name.as_str(), version);
            }
            let _ = inserts.push(Value::Array(data));
        }
        let options = self.write_options(options)?;
        self.collection()?.insert_many(&inserts, &options)?;
        // All collections except for ones using addToSet have already been
        // saved. We have left these to be handled separately to avoid checking
        // collection for uniqueness on PHP side.
        for document in documents {
            self.handle_collections(document, &options)?;
        }
        Ok(())
    }

    /// `executeUpserts($options)` for these documents.
    pub fn execute_upserts(&self, documents: &[Object], options: &PhpArray) -> Result<(), Thrown> {
        let options = self.write_options(options)?;
        for document in documents {
            self.execute_upsert(document, &options)?;
            self.handle_collections(document, &options)?;
        }
        Ok(())
    }

    fn execute_upsert(&self, document: &Object, options: &PhpArray) -> Result<(), Thrown> {
        let mut options = options.clone();
        options.insert("upsert", Value::Bool(true));
        let criteria = self.get_query_for_document(document)?;
        let mut data = self.pb.prepare_upsert_data(document)?;
        // Set the initial version for each upsert
        if let Some((name, version)) = self.initial_version(document)? {
            util::sub_array(&mut data, &Key::from("$set")).insert(name.as_str(), version);
        }
        for operator in ["$set", "$inc", "$setOnInsert"] {
            let key = Key::from(operator);
            let Some(Value::Array(values)) = data.get_mut(&key) else {
                continue;
            };
            for field in criteria.keys() {
                values.remove(field);
            }
            // Do not send empty update operators
            if values.is_empty() {
                data.remove(&key);
            }
        }
        // If there are no modifiers remaining, we're upserting a document with
        // an identifier as its only field. Since a document with the identifier
        // may already exist, the desired behavior is "insert if not exists" and
        // NOOP otherwise.
        let retry = data.is_empty();
        if retry {
            data = php_array! { "$set" => php_array! { "_id" => util::get(&criteria, "_id") } };
        }
        let collection = self.collection()?;
        let criteria = Value::Array(criteria);
        match collection.update_one(&criteria, &Value::Array(data), &options) {
            Ok(_) => Ok(()),
            Err(error)
                if retry
                    && error
                        .message
                        .to_string_lossy()
                        .contains("Mod on _id not allowed") =>
            {
                let update = php_array! { "$set" => StdClass::object(PhpArray::new()) };
                collection.update_one(&criteria, &Value::Array(update), &options)?;
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// `update($document, $options)`.
    ///
    /// # Errors
    ///
    /// `LockException` when the version in the database is another one, or
    /// the document is locked; what the driver throws.
    pub fn update(&self, document: &Object, options: &PhpArray) -> Result<(), Thrown> {
        let mut update = self.pb.prepare_update_data(document)?;
        let mut query = self.get_query_for_document(document)?;
        let set = Key::from("$set");
        if let Some(Value::Array(values)) = update.get_mut(&set) {
            for field in query.keys() {
                values.remove(field);
            }
            if values.is_empty() {
                update.remove(&set);
            }
        }
        // Include versioning logic to set the new version value in the database
        // and to ensure the version has not changed since this document object
        // instance was fetched from the database
        let next_version = if let Some(versioning) = self.versioning()? {
            let current = self.class.accessor_value(document, &versioning.field)?;
            let next = versioning.next(&current)?;
            let to_database = |version| versioning.r#type.convert_to_database_value(version);
            util::sub_array(&mut update, &set)
                .insert(versioning.name.as_str(), to_database(&next)?);
            query.insert(versioning.name.as_str(), to_database(&current)?);
            Some((versioning.field, next))
        } else {
            None
        };
        if update.is_empty() {
            return self.handle_collections(document, options);
        }
        // Include locking logic so that if the document object in memory is
        // currently locked then it will remove it, otherwise it ensures the
        // document is not locked.
        let lock_field = self.lock_field()?;
        if let Some((field, name)) = &lock_field {
            if self.class.accessor_value(document, field)?.is_truthy() {
                let mut unset = PhpArray::new();
                unset.insert(name.as_str(), Value::Bool(true));
                update.insert("$unset", Value::Array(unset));
            } else {
                query.insert(
                    name.as_str(),
                    Value::Array(php_array! { "$exists" => false }),
                );
            }
        }
        let options = self.write_options(options)?;
        let result =
            self.collection()?
                .update_one(&Value::Array(query), &Value::Array(update), &options)?;
        if (next_version.is_some() || lock_field.is_some()) && result.modified_count()? != 1 {
            return Err(mongodb_exception::lock_failed(Some(document)));
        }
        if let Some((field, version)) = next_version {
            self.class.set_accessor_value(document, &field, version)?;
        }
        self.handle_collections(document, &options)
    }

    /// `delete($document, $options)`: a `GridFS` file with its chunks.
    ///
    /// # Errors
    ///
    /// `LockException` when the document is locked, or is not there and has
    /// a version; what the driver throws.
    pub fn delete(&self, document: &Object, options: &PhpArray) -> Result<(), Thrown> {
        if self.class.read().is_file {
            let dm = self.dm()?;
            let id = dm.get_unit_of_work().get_document_identifier(document);
            return dm
                .get_document_bucket(self.class.name())?
                .delete(&self.class.get_database_identifier_value(&id)?);
        }
        let mut query = self.get_query_for_document(document)?;
        let lock_field = self.lock_field()?;
        if let Some((field, _)) = &lock_field {
            query.insert(
                field.as_str(),
                Value::Array(php_array! { "$exists" => false }),
            );
        }
        let result = self
            .collection()?
            .delete_one(&Value::Array(query), &self.write_options(options)?)?;
        if (self.class.read().is_versioned || lock_field.is_some()) && result.deleted_count()? == 0
        {
            return Err(mongodb_exception::lock_failed(Some(document)));
        }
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
        let dm = self.dm()?;
        let hydrated = hydrator::hydrate(&dm, document, &data, &Hints::default())?;
        dm.get_unit_of_work()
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

    /// `lock($document, $lockMode)`.
    ///
    /// # Errors
    ///
    /// For a class without a lock field; what the driver throws.
    pub fn lock(&self, document: &Object, lock_mode: i64) -> Result<(), Thrown> {
        self.write_lock(
            document,
            "$set",
            Value::Int(lock_mode),
            Value::Int(lock_mode),
        )
    }

    /// `unlock($document)`.
    ///
    /// # Errors
    ///
    /// As [`lock`](Self::lock).
    pub fn unlock(&self, document: &Object) -> Result<(), Thrown> {
        self.write_lock(document, "$unset", Value::Bool(true), Value::Null)
    }

    fn write_lock(
        &self,
        document: &Object,
        operator: &str,
        stored: Value,
        held: Value,
    ) -> Result<(), Thrown> {
        let field = self.class.read().lock_field.clone().unwrap_or_default();
        let name = util::string(&self.class.get_field_mapping(&field)?, "name").unwrap_or_default();
        let id = self
            .dm()?
            .get_unit_of_work()
            .get_document_identifier(document);
        let criteria = php_array! { "_id" => self.class.get_database_identifier_value(&id)? };
        let mut fields = PhpArray::new();
        fields.insert(name.as_str(), stored);
        let mut update = PhpArray::new();
        update.insert(operator, Value::Array(fields));
        self.collection()?.update_one(
            &Value::Array(criteria),
            &Value::Array(update),
            &PhpArray::new(),
        )?;
        self.class.set_accessor_value(document, &field, held)
    }

    fn get_query_for_document(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let dm = self.dm()?;
        let id = dm.get_unit_of_work().get_document_identifier(document);
        let query = php_array! { "_id" => self.class.get_database_identifier_value(&id)? };
        Ok(PhpArray::merge(&[
            &query,
            &self.get_shard_key_query(document)?,
        ]))
    }

    /// `getShardKeyQuery($document)`: the values of the shard key's fields
    /// (private upstream).
    ///
    /// # Errors
    ///
    /// When the shard key of a stored document changed.
    pub fn get_shard_key_query(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let dm = &self.dm()?;
        let mut query = PhpArray::new();
        if !self.class.read().is_sharded() {
            return Ok(query);
        }
        let shard_key = self.class.read().shard_key.clone();
        let uow = dm.get_unit_of_work();
        let data = uow.get_document_actual_data(document)?;
        for key in util::array(&shard_key, "keys").keys() {
            let key = util::key_string(key);
            let mapping = self
                .class
                .read()
                .get_field_mapping_by_db_field_name(&key)?
                .clone();
            let field = util::string(&mapping, "fieldName").unwrap_or_default();
            self.guard_missing_shard_key(dm, document, &key, &field, &data)?;
            let value = util::get(&data, &field);
            if util::int(&mapping, "association") == Some(REFERENCE_ONE)
                && let Value::Object(object) = &value
            {
                for (name, value) in self.prepare_reference(&key, object, &mapping, false)? {
                    query.insert(name.as_str(), value);
                }
            } else {
                let type_name = util::string(&mapping, "type").unwrap_or_default();
                query.insert(
                    key.as_str(),
                    types::get_type(&type_name)?.convert_to_database_value(&value)?,
                );
            }
        }
        Ok(query)
    }

    /// `guardMissingShardKey()`: the shard key cannot change and must have a
    /// value.
    fn guard_missing_shard_key(
        &self,
        dm: &DocumentManager,
        document: &Object,
        shard_key_field: &str,
        field_name: &str,
        data: &PhpArray,
    ) -> Result<(), Thrown> {
        let uow = dm.get_unit_of_work();
        if uow.is_scheduled_for_update(document)
            && let Value::Array(change) =
                util::get(&uow.get_document_change_set(document), field_name)
        {
            let mut values = change.values();
            let same = match (values.next(), values.next()) {
                (Some(Value::Object(old)), Some(Value::Object(new))) => util::same(old, new),
                (Some(old), Some(new)) => old.identical(new),
                _ => true,
            };
            if !same {
                return Err(mongodb_exception::shard_key_field_cannot_be_changed(
                    shard_key_field,
                    self.class.name(),
                ));
            }
        }
        if util::isset(data, field_name) {
            return Ok(());
        }
        Err(mongodb_exception::shard_key_field_missing(
            shard_key_field,
            self.class.name(),
        ))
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
        hints: &Hints,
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
        let criteria = self.prepare_criteria(&criteria)?;
        let options = Self::options(sort, None, None, self)?;
        let result = self
            .collection()?
            .find_one(&Value::Array(criteria), &options)?;
        let Value::Array(result) = result else {
            return Ok(None);
        };
        if let Some((_, name)) = self.lock_field()?
            && util::int(&result, &name) == Some(lock_mode::PESSIMISTIC_WRITE)
        {
            return Err(mongodb_exception::lock_failed(document.as_ref()));
        }
        self.create_document(&result, document, hints).map(Some)
    }

    /// The criteria of a query, with the discriminator and the filters.
    fn prepare_criteria(&self, criteria: &PhpArray) -> Result<PhpArray, Thrown> {
        self.add_filter_to_prepared_query(
            self.add_discriminator_to_prepared_query(
                self.prepare_query_or_new_obj(criteria, false)?,
            ),
        )
    }

    /// `loadAll($criteria, $sort, $limit, $skip)`: a caching iterator of the
    /// documents.
    ///
    /// # Errors
    ///
    /// What the query throws.
    pub fn load_all(
        &self,
        criteria: &PhpArray,
        sort: Option<&PhpArray>,
        limit: Option<i64>,
        skip: Option<i64>,
    ) -> Result<CachingIterator, Thrown> {
        let criteria = self.prepare_criteria(criteria)?;
        let options = Self::options(sort, limit, skip, self)?;
        let cursor = self.collection()?.find(&Value::Array(criteria), &options)?;
        CachingIterator::new(Box::new(HydratingIterator::new(
            cursor.php_iterator(),
            self.dm()?,
            self.class.clone(),
            Hints::default(),
        )?))
    }

    /// `loadCollection($collection)`: puts the elements in the collection.
    ///
    /// # Errors
    ///
    /// `PersistentCollectionException` for a collection without an owner;
    /// `HydratorException` for data that does not fit; what the query
    /// throws.
    pub fn load_collection(&self, collection: &PersistentCollection) -> Result<(), Thrown> {
        let mapping = collection.get_mapping();
        match util::int(&mapping, "association") {
            Some(EMBED_MANY) => self.load_embed_many_collection(collection, &mapping),
            Some(REFERENCE_MANY) if util::not_empty(&mapping, "repositoryMethod") => {
                let documents = self
                    .create_reference_many_with_repository_method_cursor(collection)?
                    .to_array()?;
                for (key, document) in documents.iter() {
                    Self::put(collection, &mapping, key, document.clone())?;
                }
                Ok(())
            }
            Some(REFERENCE_MANY) if util::is_true(&mapping, "isOwningSide") => {
                self.load_reference_many_collection_owning_side(collection, &mapping)
            }
            Some(REFERENCE_MANY) => {
                let documents = self
                    .create_reference_many_inverse_side_query(collection)?
                    .to_array()?;
                for document in documents.values() {
                    collection.add(document.clone())?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// `$collection->set($key, $element)` for a hash, else
    /// `$collection->add($element)`.
    fn put(
        collection: &PersistentCollection,
        mapping: &PhpArray,
        key: &Key,
        element: Value,
    ) -> Result<(), Thrown> {
        let strategy = util::string(mapping, "strategy").unwrap_or_default();
        if class_metadata::is_hash(&strategy) {
            collection.set(key, element)
        } else {
            collection.add(element)
        }
    }

    fn owner_of(collection: &PersistentCollection) -> Result<Object, Thrown> {
        collection
            .get_owner()
            .ok_or_else(exception::owner_required_to_load_collection)
    }

    fn load_embed_many_collection(
        &self,
        collection: &PersistentCollection,
        mapping: &PhpArray,
    ) -> Result<(), Thrown> {
        let embedded_documents = collection.get_mongo_data();
        if embedded_documents.is_empty() {
            return Ok(());
        }
        let owner = Self::owner_of(collection)?;
        let dm = self.dm()?;
        let hints = collection.get_hints();
        let name = util::string(mapping, "name").unwrap_or_default();
        for (key, data) in embedded_documents.iter() {
            let path = util::key_string(key);
            let Value::Array(data) = data else {
                return Err(mongodb_exception::association_item_type_mismatch(
                    owner.class(),
                    &name,
                    &path,
                    "array",
                    util::gettype(data),
                ));
            };
            let document = hydrator::embedded_document(
                &dm,
                mapping,
                &owner,
                &format!("{name}.{path}"),
                data,
                &hints,
            )?;
            Self::put(collection, mapping, key, Value::Object(document))?;
        }
        Ok(())
    }

    fn load_reference_many_collection_owning_side(
        &self,
        collection: &PersistentCollection,
        mapping: &PhpArray,
    ) -> Result<(), Thrown> {
        let owner = Self::owner_of(collection)?;
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let store_as = util::string(mapping, "storeAs").unwrap_or_default();
        let sorted = util::not_empty(mapping, "sort");
        let mut grouped_ids: Vec<(String, Vec<Value>)> = Vec::new();
        for (key, reference) in collection.get_mongo_data().iter() {
            let class_name = dm.get_class_name_for_association(mapping, reference)?;
            if store_as != class_metadata::REFERENCE_STORE_AS_ID
                && !matches!(reference, Value::Array(_))
            {
                return Err(mongodb_exception::association_item_type_mismatch(
                    owner.class(),
                    &util::string(mapping, "name").unwrap_or_default(),
                    &util::key_string(key),
                    "array",
                    util::gettype(reference),
                ));
            }
            let identifier = hydrator::get_reference_id(reference, &store_as);
            let id = dm
                .get_class_metadata(&class_name)?
                .get_php_identifier_value(&identifier)?;
            // create a reference to the class and id
            let document = Value::Object(dm.get_reference(&class_name, &id)?);
            // only query for the referenced object if it is not already
            // initialized or the collection is sorted
            let query = sorted || uow.is_uninitialized_object(&document);
            // no custom sort so add the references right now in the order they
            // are embedded
            if !sorted {
                Self::put(collection, mapping, key, document)?;
            }
            if !query {
                continue;
            }
            match grouped_ids.iter_mut().find(|(name, _)| *name == class_name) {
                Some((_, ids)) => ids.push(identifier),
                None => grouped_ids.push((class_name, vec![identifier])),
            }
        }
        for (class_name, ids) in grouped_ids {
            let class = dm.get_class_metadata(&class_name)?;
            let criteria = CriteriaMerger::merge([
                php_array! { "_id" => php_array! { "$in" => PhpArray::list(ids) } },
                dm.get_filter_collection().get_filter_criteria(&class)?,
                util::array(mapping, "criteria"),
            ]);
            let criteria = uow
                .get_document_persister(&class_name)?
                .prepare_query_or_new_obj(&criteria, false)?;
            let mut options = PhpArray::new();
            if util::isset(mapping, "sort") {
                options.insert(
                    "sort",
                    Value::Array(self.prepare_sort(&util::array(mapping, "sort"))?),
                );
            }
            for option in ["limit", "skip"] {
                if util::isset(mapping, option) {
                    options.insert(option, util::get(mapping, option));
                }
            }
            if let Some(read_preference) = collection.get_hints().read_preference {
                options.insert("readPreference", Value::Object(read_preference));
            }
            let cursor = dm
                .get_document_collection(&class_name)?
                .find(&Value::Array(criteria), &options)?;
            for data in cursor.to_array()? {
                let Value::Array(data) = data else {
                    continue;
                };
                let document = uow.get_by_id(&util::get(&data, "_id"), &class)?;
                if uow.is_uninitialized_object(&Value::Object(document.clone())) {
                    let hydrated = hydrator::hydrate(&dm, &document, &data, &Hints::default())?;
                    uow.set_original_document_data(&document, hydrated);
                }
                if sorted {
                    collection.add(Value::Object(document))?;
                }
            }
        }
        Ok(())
    }

    /// `createReferenceManyInverseSideQuery($collection)`.
    ///
    /// # Errors
    ///
    /// `PersistentCollectionException` for a collection without an owner;
    /// for a class without metadata.
    pub fn create_reference_many_inverse_side_query(
        &self,
        collection: &PersistentCollection,
    ) -> Result<Query, Thrown> {
        let mapping = collection.get_mapping();
        let owner = Self::owner_of(collection)?;
        let dm = self.dm()?;
        let owner_class = dm.get_class_metadata(owner.class())?;
        let target_document = util::string(&mapping, "targetDocument").unwrap_or_default();
        let target_class = dm.get_class_metadata(&target_document)?;
        let mapped_by = util::string(&mapping, "mappedBy").unwrap_or_default();
        let store_as = target_class
            .read()
            .field_mapping(&mapped_by)
            .and_then(|mapping| util::string(mapping, "storeAs"))
            .unwrap_or_else(|| class_metadata::REFERENCE_STORE_AS_DB_REF.to_owned());
        let mut by_owner = PhpArray::new();
        by_owner.insert(
            hydrator::get_reference_field_name(&store_as, &mapped_by).as_str(),
            owner_class.get_identifier_object(&owner)?,
        );
        let criteria = CriteriaMerger::merge([
            by_owner,
            dm.get_filter_collection()
                .get_filter_criteria(&target_class)?,
            util::array(&mapping, "criteria"),
        ]);
        let criteria = dm
            .get_unit_of_work()
            .get_document_persister(&target_document)?
            .prepare_query_or_new_obj(&criteria, false)?;
        let mut builder = Builder::new(&dm, target_document.as_str());
        builder.set_query_array(criteria);
        if util::isset(&mapping, "sort") {
            builder.sort_by(&util::array(&mapping, "sort"));
        }
        if let Some(limit) = util::int(&mapping, "limit") {
            builder.limit(limit);
        }
        if let Some(skip) = util::int(&mapping, "skip") {
            builder.skip(skip);
        }
        for field in util::array(&mapping, "prime").values() {
            builder
                .field(&util::to_string(field)?.to_string_lossy())
                .prime(true);
        }
        let mut query = builder.get_query()?;
        if let Some(read_preference) = collection.get_hints().read_preference {
            query.set_read_preference(Some(read_preference));
        }
        Ok(query)
    }

    /// `createReferenceManyWithRepositoryMethodCursor($collection)`.
    ///
    /// # Errors
    ///
    /// `BadMethodCallException` when the method does not return an iterator;
    /// what the method throws.
    pub fn create_reference_many_with_repository_method_cursor(
        &self,
        collection: &PersistentCollection,
    ) -> Result<Box<dyn ResultIterator>, Thrown> {
        let mapping = collection.get_mapping();
        let dm = self.dm()?;
        let method = util::string(&mapping, "repositoryMethod").unwrap_or_default();
        let target_document = util::string(&mapping, "targetDocument").unwrap_or_default();
        let owner = collection.get_owner().map_or(Value::Null, Value::Object);
        let result = dm
            .get_repository(&target_document)?
            .call(&method, &[owner])?;
        let iterator = match &result {
            Value::Object(object) => result_iterator(object),
            _ => None,
        }
        .ok_or_else(|| {
            Thrown::new(
                "BadMethodCallException",
                format!("Expected repository method {method} to return an iterable object"),
                0,
            )
        })?;
        let prime = util::array(&mapping, "prime");
        if prime.is_empty() {
            return Ok(iterator);
        }
        let primers: Primers = prime
            .values()
            .map(|field| Ok((util::to_string(field)?.to_string_lossy().into_owned(), None)))
            .collect::<Result<_, Thrown>>()?;
        Ok(Box::new(PrimingIterator::new(
            iterator,
            dm.get_class_metadata(&target_document)?,
            ReferencePrimer::new(dm),
            primers,
            collection.get_hints(),
        )))
    }

    fn create_document(
        &self,
        result: &PhpArray,
        document: Option<Object>,
        hints: &Hints,
    ) -> Result<Object, Thrown> {
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let mut hints = hints.clone();
        if let Some(document) = &document {
            hints.refresh = true;
            let id = self
                .class
                .get_php_identifier_value(&util::get(result, "_id"))?;
            uow.register_managed(document, &id, result.clone())?;
        }
        uow.get_or_create_document(self.class.name(), result, &hints, document)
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

    /// `prepareProjection($fields)`.
    ///
    /// # Errors
    ///
    /// For a class without metadata.
    pub fn prepare_projection(&self, fields: &PhpArray) -> Result<PhpArray, Thrown> {
        let mut projection = PhpArray::new();
        for (key, value) in fields.iter() {
            let name = self.prepare_field_name(&util::key_string(key))?;
            projection.insert(name.as_str(), value.clone());
        }
        Ok(projection)
    }

    /// `addFilterToPreparedQuery($preparedQuery)`: with the criteria of the
    /// enabled filters.
    ///
    /// # Errors
    ///
    /// What a filter throws.
    pub fn add_filter_to_prepared_query(&self, query: PhpArray) -> Result<PhpArray, Thrown> {
        let dm = self.dm()?;
        let criteria = dm
            .get_filter_collection()
            .get_filter_criteria(&self.class)?;
        if criteria.is_empty() {
            return Ok(query);
        }
        Ok(CriteriaMerger::merge([
            query,
            self.prepare_query_or_new_obj(&criteria, false)?,
        ]))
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
        let reference = self.dm()?.create_reference(value, mapping)?;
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
                    self.dm()?
                        .get_metadata_factory()
                        .is_transient(object.class()),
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
            {
                match self.prepare_reference(&field_name, object, &mapping, in_new_obj) {
                    // do nothing in case passed object is not mapped document
                    Err(error) if error.class == MAPPING_EXCEPTION => {}
                    prepared => return prepared,
                }
            }
            let store_as = util::string(&mapping, "storeAs").unwrap_or_default();
            let empty = match value {
                Value::Null => true,
                Value::Array(a) => a.is_empty(),
                Value::Object(object) => object.properties().is_empty(),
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
            let target = self.dm()?.get_class_metadata(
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
            self.dm()?.get_class_metadata(&target)?
        } else if let Value::Object(object) = value
            && matches!(
                self.dm()?
                    .get_metadata_factory()
                    .is_transient(object.class()),
                Ok(false)
            )
        {
            self.dm()?.get_class_metadata(object.class())?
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

/// The version field of a class.
struct Versioning {
    field: String,
    /// In the database.
    name: String,
    r#type: TypeRef,
}

impl Versioning {
    /// `$type->getNextVersion($current)`.
    fn next(&self, current: &Value) -> Result<Value, Thrown> {
        self.r#type.next_version(current).unwrap_or(Ok(Value::Null))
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

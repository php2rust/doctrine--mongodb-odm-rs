//! `Doctrine\ODM\MongoDB\DocumentManager`: the entry point of the ODM.
//!
//! It holds the MongoDB client, the configuration, the metadata factory, the
//! unit of work, the event manager and the schema manager, and gives the
//! databases, collections and repositories of the mapped documents.
//!
//! Upstream: doctrine/mongodb-odm src/DocumentManager.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager is shared by its unit of work, repositories and event arguments"
)]

use std::any::Any;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_event_manager::{EventManager, EventManagerInterface};
use php2rs_doctrine_persistence::mapping::{
    AbstractClassMetadataFactory, ClassMetadata as PersistenceClassMetadata,
    ClassMetadataFactory as PersistenceClassMetadataFactory,
};
use php2rs_doctrine_persistence::{ObjectManager, ObjectRepository};
use php2rs_mongodb_mongodb::gridfs::Bucket;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::{ClientEncryption, ReadPreference};
use php2rs_mongodb_mongodb::{Client, Collection, Database};

use crate::configuration::Configuration;
use crate::mapping::class_metadata::{
    ClassMetadata, INHERITANCE_TYPE_SINGLE_COLLECTION, REFERENCE_STORE_AS_DB_REF,
    REFERENCE_STORE_AS_DB_REF_WITH_DB, REFERENCE_STORE_AS_ID, REFERENCE_STORE_AS_REF,
};
use crate::mapping::class_metadata_factory::ClassMetadataFactory;
use crate::mapping::mapping_exception;
use crate::poison::IgnorePoison;
use crate::proxy::ProxyFactory;
use crate::query::{Builder, FilterCollection};
use crate::repository::{DocumentRepository, RepositoryFactory};
use crate::schema_manager::SchemaManager;
use crate::unit_of_work::UnitOfWork;
use crate::{aggregation, deprecation, mongodb_exception, util};

/// `DocumentManager::CLIENT_TYPEMAP`.
pub fn client_type_map() -> PhpArray {
    php_array! { "root" => "array", "document" => "array" }
}

/// `new ReadPreference($metadata->readPreference,
/// $metadata->readPreferenceTags)`.
fn read_preference_of(metadata: &ClassMetadata) -> Result<Option<Value>, Thrown> {
    let info = metadata.read();
    info.read_preference
        .as_deref()
        .map(|mode| {
            ReadPreference::with_options(mode, Some(&info.read_preference_tags), &PhpArray::new())
                .map(|preference| Value::Object(Arc::new(preference)))
        })
        .transpose()
}

/// `DocumentManager`.
pub struct DocumentManager {
    client: Client,
    config: RwLock<Arc<Configuration>>,
    metadata_factory: Arc<ClassMetadataFactory>,
    unit_of_work: UnitOfWork,
    event_manager: Arc<dyn EventManagerInterface>,
    schema_manager: SchemaManager,
    proxy_factory: ProxyFactory,
    repository_factory: Arc<dyn RepositoryFactory>,
    document_databases: Mutex<Vec<(String, Database)>>,
    document_collections: Mutex<Vec<(String, Collection)>>,
    document_buckets: Mutex<Vec<(String, Bucket)>>,
    filter_collection: FilterCollection,
    closed: AtomicBool,
    this: Weak<Self>,
}

impl fmt::Debug for DocumentManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentManager")
            .field("closed", &self.closed.load(Ordering::Relaxed))
            .finish_non_exhaustive()
    }
}

impl DocumentManager {
    /// `DocumentManager::create($client, $config, $eventManager)`: a
    /// client for `mongodb://127.0.0.1` when none is given.
    pub fn create(
        client: Option<Client>,
        config: Option<Configuration>,
        event_manager: Option<Arc<dyn EventManagerInterface>>,
    ) -> Result<Arc<Self>, Thrown> {
        mongodb_exception::register_classes();
        let config = config.unwrap_or_default();
        let client = match client {
            Some(client) => client,
            None => Client::new(
                Some("mongodb://127.0.0.1"),
                &PhpArray::new(),
                &config.get_driver_options(),
            )?,
        };
        let metadata_factory = Arc::new(ClassMetadataFactory::new());
        let repository_factory = config.get_repository_factory();
        let dm = Arc::new_cyclic(|weak: &Weak<Self>| Self {
            client,
            config: RwLock::new(Arc::new(config)),
            metadata_factory,
            unit_of_work: UnitOfWork::new(weak.clone()),
            event_manager: event_manager.unwrap_or_else(|| Arc::new(EventManager::new())),
            schema_manager: SchemaManager::new(weak.clone()),
            proxy_factory: ProxyFactory::new(weak.clone()),
            repository_factory,
            document_databases: Mutex::new(Vec::new()),
            document_collections: Mutex::new(Vec::new()),
            document_buckets: Mutex::new(Vec::new()),
            filter_collection: FilterCollection::new(weak.clone()),
            closed: AtomicBool::new(false),
            this: weak.clone(),
        });
        dm.metadata_factory
            .set_document_manager(Arc::downgrade(&dm));
        if let Some(cache_driver) = dm.get_configuration().get_metadata_cache() {
            dm.metadata_factory.set_cache(cache_driver);
        }
        Ok(dm)
    }

    fn arc(&self) -> Result<Arc<Self>, Thrown> {
        self.this
            .upgrade()
            .ok_or_else(mongodb_exception::document_manager_closed)
    }

    /// `getClient()`.
    pub const fn get_client(&self) -> &Client {
        &self.client
    }

    /// `getProxyFactory()`.
    pub const fn get_proxy_factory(&self) -> &ProxyFactory {
        &self.proxy_factory
    }

    /// `getMetadataFactory()`.
    pub const fn get_metadata_factory(&self) -> &Arc<ClassMetadataFactory> {
        &self.metadata_factory
    }

    /// `getUnitOfWork()`.
    pub const fn get_unit_of_work(&self) -> &UnitOfWork {
        &self.unit_of_work
    }

    /// `getEventManager()`, which other document managers may share.
    pub fn get_event_manager(&self) -> Arc<dyn EventManagerInterface> {
        Arc::clone(&self.event_manager)
    }

    /// `getConfiguration()`.
    pub fn get_configuration(&self) -> Arc<Configuration> {
        Arc::clone(&self.config.read().ignore_poison())
    }

    /// Changes the configuration, as PHP code does with the object that
    /// `getConfiguration()` gives.
    pub fn update_configuration<T>(&self, update: impl FnOnce(&mut Configuration) -> T) -> T {
        update(Arc::make_mut(&mut self.config.write().ignore_poison()))
    }

    /// `getSchemaManager()`.
    pub const fn get_schema_manager(&self) -> &SchemaManager {
        &self.schema_manager
    }

    /// `getClassMetadata($className)`.
    pub fn get_class_metadata(&self, class_name: &str) -> Result<Arc<ClassMetadata>, Thrown> {
        AbstractClassMetadataFactory::get_metadata_for(
            &*self.metadata_factory,
            class_name.trim_start_matches('\\'),
        )
    }

    /// `getDocumentDatabase($className)`.
    pub fn get_document_database(&self, class_name: &str) -> Result<Database, Thrown> {
        let metadata = self.get_class_metadata(class_name)?;
        let name = metadata.name().to_owned();
        if let Some(db) = of_class(&self.document_databases, &name) {
            return Ok(db);
        }
        let db_name = metadata
            .get_database()
            .filter(|db| !db.is_empty())
            .or_else(|| {
                self.get_configuration()
                    .get_default_db()
                    .filter(|db| !db.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "doctrine".to_owned());
        let db = self.client.get_database(&db_name, &PhpArray::new())?;
        self.document_databases
            .lock()
            .ignore_poison()
            .push((name, db.clone()));
        Ok(db)
    }

    /// `getDocumentDatabases()`.
    pub fn get_document_databases(&self) -> Vec<Database> {
        self.document_databases
            .lock()
            .ignore_poison()
            .iter()
            .map(|(_, value)| value.clone())
            .collect()
    }

    /// `getDocumentCollection($className)`.
    pub fn get_document_collection(&self, class_name: &str) -> Result<Collection, Thrown> {
        let metadata = self.get_class_metadata(class_name)?;
        if metadata.read().is_file {
            return Ok(self
                .get_document_bucket(class_name)?
                .files_collection()
                .clone());
        }
        let collection_name = metadata.get_collection();
        if collection_name.is_empty() {
            return Err(mongodb_exception::document_not_mapped_to_collection(
                class_name,
            ));
        }
        if let Some(collection) = of_class(&self.document_collections, class_name) {
            return Ok(collection);
        }
        let db = self.get_document_database(class_name)?;
        let mut options = PhpArray::new();
        options.insert("typeMap", Value::Array(client_type_map()));
        if let Some(read_preference) = read_preference_of(&metadata)? {
            options.insert("readPreference", read_preference);
        }
        let collection = db.get_collection(&collection_name, &options)?;
        self.document_collections
            .lock()
            .ignore_poison()
            .push((class_name.to_owned(), collection.clone()));
        Ok(collection)
    }

    /// `getDocumentBucket($className)`: the `GridFS` bucket of a file class.
    ///
    /// # Errors
    ///
    /// `MongoDBException` for a class that is not a file.
    pub fn get_document_bucket(&self, class_name: &str) -> Result<Bucket, Thrown> {
        let metadata = self.get_class_metadata(class_name)?;
        let (is_file, bucket_name) = {
            let info = metadata.read();
            (info.is_file, info.bucket_name.clone().unwrap_or_default())
        };
        if !is_file {
            return Err(
                mongodb_exception::document_bucket_only_available_for_grid_fs_files(class_name),
            );
        }
        if bucket_name.is_empty() {
            return Err(mongodb_exception::document_not_mapped_to_collection(
                class_name,
            ));
        }
        if let Some(bucket) = of_class(&self.document_buckets, class_name) {
            return Ok(bucket);
        }
        let mut options =
            php_array! { "bucketName" => bucket_name, "typeMap" => client_type_map() };
        if let Some(read_preference) = read_preference_of(&metadata)? {
            options.insert("readPreference", read_preference);
        }
        let bucket = self
            .get_document_database(class_name)?
            .select_grid_fs_bucket(&options)?;
        self.document_buckets
            .lock()
            .ignore_poison()
            .push((class_name.to_owned(), bucket.clone()));
        Ok(bucket)
    }

    /// `createQueryBuilder($documentName)`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` when the document manager is gone.
    pub fn create_query_builder(&self, document_name: &str) -> Result<Builder, Thrown> {
        Ok(Builder::new(&self.arc()?, document_name))
    }

    /// `createAggregationBuilder($documentName)`.
    ///
    /// # Errors
    ///
    /// For a class that is not a document.
    pub fn create_aggregation_builder(
        &self,
        document_name: &str,
    ) -> Result<aggregation::Builder, Thrown> {
        aggregation::Builder::new(&self.arc()?, document_name)
    }

    /// `getFilterCollection()`.
    pub const fn get_filter_collection(&self) -> &FilterCollection {
        &self.filter_collection
    }

    /// `merge($object)`: the managed document with the state of this one.
    ///
    /// # Errors
    ///
    /// As [`UnitOfWork::merge`].
    pub fn merge(&self, document: &Object) -> Result<Object, Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.merge(document)
    }

    /// `lock($document, $lockMode, $lockVersion)`.
    ///
    /// # Errors
    ///
    /// As [`UnitOfWork::lock_document`].
    pub fn lock(
        &self,
        document: &Object,
        lock_mode: i64,
        lock_version: Option<&Value>,
    ) -> Result<(), Thrown> {
        self.unit_of_work
            .lock_document(document, lock_mode, lock_version)
    }

    /// `unlock($document)`.
    ///
    /// # Errors
    ///
    /// As [`UnitOfWork::unlock_document`].
    pub fn unlock(&self, document: &Object) -> Result<(), Thrown> {
        self.unit_of_work.unlock_document(document)
    }

    /// `find($className, $id, $lockMode, $lockVersion)`.
    ///
    /// # Errors
    ///
    /// As [`DocumentRepository::find_with_lock`].
    pub fn find_with_lock(
        &self,
        class_name: &str,
        id: &Value,
        lock_mode: i64,
        lock_version: Option<&Value>,
    ) -> Result<Option<Object>, Thrown> {
        self.get_repository(class_name)?
            .find_with_lock(id, lock_mode, lock_version)
    }

    /// `getClientEncryption()`: the driver has no automatic encryption, so
    /// this is always an error.
    ///
    /// # Errors
    ///
    /// `ConfigurationException` when the encryption is not configured.
    pub fn get_client_encryption(&self) -> Result<Box<dyn ClientEncryption>, Thrown> {
        self.client
            .create_client_encryption(&self.get_configuration().get_client_encryption_options()?)
    }

    /// `getDocumentCollections()`.
    pub fn get_document_collections(&self) -> Vec<Collection> {
        self.document_collections
            .lock()
            .ignore_poison()
            .iter()
            .map(|(_, value)| value.clone())
            .collect()
    }

    /// `getRepository($className)`: what the repository factory gives.
    pub fn get_repository(&self, class_name: &str) -> Result<Arc<DocumentRepository>, Thrown> {
        self.repository_factory
            .get_repository(&self.arc()?, class_name)
    }

    fn error_if_closed(&self) -> Result<(), Thrown> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(mongodb_exception::document_manager_closed());
        }
        Ok(())
    }

    /// `isOpen()`.
    pub fn is_open(&self) -> bool {
        !self.closed.load(Ordering::SeqCst)
    }

    /// `close()`.
    pub fn close(&self) -> Result<(), Thrown> {
        self.clear_class(None)?;
        self.closed.store(true, Ordering::SeqCst);
        Ok(())
    }

    /// `persist($document)`.
    pub fn persist(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.persist(document)
    }

    /// `remove($document)`.
    pub fn remove(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.remove(document)
    }

    /// `refresh($document)`.
    pub fn refresh(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.refresh(document)
    }

    /// `detach($document)`.
    pub fn detach(&self, document: &Object) -> Result<(), Thrown> {
        self.unit_of_work.detach(document)
    }

    /// `flush($options)`.
    pub fn flush_with(&self, options: &PhpArray) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.commit(options)
    }

    /// `flush()`.
    pub fn flush(&self) -> Result<(), Thrown> {
        self.flush_with(&PhpArray::new())
    }

    /// `clear($objectName)` (a name is deprecated upstream).
    pub fn clear_class(&self, object_name: Option<&str>) -> Result<(), Thrown> {
        if object_name.is_some() {
            deprecation::trigger(
                "2.4",
                "Calling Doctrine\\ODM\\MongoDB\\DocumentManager::clear() with any arguments to clear specific documents is deprecated and will not be supported in Doctrine ODM 3.0.",
            )?;
        }
        self.unit_of_work.clear(object_name)
    }

    /// `clear()`.
    pub fn clear(&self) -> Result<(), Thrown> {
        self.clear_class(None)
    }

    /// `contains($document)`.
    pub fn contains(&self, document: &Object) -> bool {
        self.unit_of_work.is_scheduled_for_insert(document)
            || (self
                .unit_of_work
                .is_in_identity_map(document)
                .unwrap_or(false)
                && !self.unit_of_work.is_scheduled_for_delete(document))
    }

    /// `find($className, $id)`.
    pub fn find(&self, class_name: &str, id: &Value) -> Result<Option<Object>, Thrown> {
        self.get_repository(class_name)?.find(id)
    }

    /// `getReference($documentName, $identifier)`: the managed document,
    /// else a lazy one ([`ProxyFactory::get_proxy`]).
    pub fn get_reference(&self, document_name: &str, identifier: &Value) -> Result<Object, Thrown> {
        let class = self.get_class_metadata(document_name)?;
        if let Some(document) = self.unit_of_work.try_get_by_id(identifier, &class)? {
            return Ok(document);
        }
        let document = self.proxy_factory.get_proxy(&class, identifier)?;
        // A class without lazy ghosts is loaded, and managed, already.
        if self
            .unit_of_work
            .try_get_by_id(identifier, &class)?
            .is_none()
        {
            let mut data = PhpArray::new();
            data.insert(class.identifier().unwrap_or_default(), identifier.clone());
            self.unit_of_work
                .register_managed(&document, identifier, data)?;
        }
        Ok(document)
    }

    /// `getPartialReference($documentName, $identifier)`.
    pub fn get_partial_reference(
        &self,
        document_name: &str,
        identifier: &Value,
    ) -> Result<Object, Thrown> {
        let class = self.get_class_metadata(document_name)?;
        if let Some(document) = self.unit_of_work.try_get_by_id(identifier, &class)? {
            return Ok(document);
        }
        let document = class.new_instance()?;
        class.set_identifier_value(&document, identifier)?;
        self.unit_of_work
            .register_managed(&document, identifier, PhpArray::new())?;
        Ok(document)
    }

    /// `createReference($document, $referenceMapping)`.
    pub fn create_reference(
        &self,
        document: &Object,
        reference_mapping: &PhpArray,
    ) -> Result<Value, Thrown> {
        let class = self.get_class_metadata(document.class())?;
        let id = self.unit_of_work.get_document_identifier(document);
        if id.is_null() {
            return Err(mongodb_exception::runtime(format!(
                "Cannot create a DBRef for class {} without an identifier. Have you forgotten to persist/merge the document first?",
                class.name()
            )));
        }
        let store_as = util::string(reference_mapping, "storeAs");
        let mut reference = PhpArray::new();
        match store_as.as_deref() {
            Some(REFERENCE_STORE_AS_ID) => {
                if class.read().inheritance_type == INHERITANCE_TYPE_SINGLE_COLLECTION {
                    return Err(
                        mapping_exception::simple_reference_must_not_target_discriminated_document(
                            &util::string(reference_mapping, "targetDocument").unwrap_or_default(),
                        ),
                    );
                }
                return class.get_database_identifier_value(&id);
            }
            Some(REFERENCE_STORE_AS_REF) => {
                reference.insert("id", class.get_database_identifier_value(&id)?);
            }
            Some(REFERENCE_STORE_AS_DB_REF) => {
                reference.insert("$ref", Value::from(class.get_collection().as_str()));
                reference.insert("$id", class.get_database_identifier_value(&id)?);
            }
            Some(REFERENCE_STORE_AS_DB_REF_WITH_DB) => {
                reference.insert("$ref", Value::from(class.get_collection().as_str()));
                reference.insert("$id", class.get_database_identifier_value(&id)?);
                let db = self.get_document_database(class.name())?;
                reference.insert("$db", Value::from(db.database_name()));
            }
            other => {
                return Err(mongodb_exception::invalid_argument(format!(
                    "Reference type {} is invalid.",
                    other.unwrap_or_default()
                )));
            }
        }
        for (key, value) in Self::get_discriminator_data(reference_mapping, &class)?.iter() {
            if !reference.contains_key(key) {
                reference.insert(key.clone(), value.clone());
            }
        }
        Ok(Value::Array(reference))
    }

    fn get_discriminator_data(
        reference_mapping: &PhpArray,
        class: &ClassMetadata,
    ) -> Result<PhpArray, Thrown> {
        let info = class.read().clone();
        let (field, mut value, map) = util::string(reference_mapping, "discriminatorField")
            .map_or_else(
                || {
                    (
                        info.discriminator_field.clone(),
                        info.discriminator_value.as_ref().map(|k| match k {
                            Key::Int(i) => Value::Int(*i),
                            Key::Str(s) => Value::String(s.clone()),
                        }),
                        info.discriminator_map.clone(),
                    )
                },
                |field| {
                    (
                        Some(field),
                        None,
                        util::array(reference_mapping, "discriminatorMap"),
                    )
                },
            );
        let Some(field) = field else {
            return Ok(PhpArray::new());
        };
        if value.is_none() {
            if map.is_empty() {
                value = Some(Value::from(info.name.as_str()));
            } else if let Some((key, _)) = map.iter().find(|(_, v)| {
                util::to_string(v).is_ok_and(|s| s.as_bytes() == info.name.as_bytes())
            }) {
                value = Some(match key {
                    Key::Int(i) => Value::Int(*i),
                    Key::Str(s) => Value::String(s.clone()),
                });
            }
        }
        let Some(value) = value else {
            return Err(mapping_exception::unlisted_class_in_discriminator_map(
                &info.name,
            ));
        };
        let mut data = PhpArray::new();
        data.insert(field.as_str(), value);
        Ok(data)
    }

    /// `getClassNameForAssociation($mapping, $data)`.
    pub fn get_class_name_for_association(
        &self,
        mapping: &PhpArray,
        data: &Value,
    ) -> Result<String, Thrown> {
        let data_field = |field: &str| match data {
            Value::Array(array) if util::isset(array, field) => Some(util::get(array, field)),
            _ => None,
        };
        let mut discriminator_value = None;
        if let Some(field) = util::string(mapping, "discriminatorField")
            && let Some(value) = data_field(&field)
        {
            discriminator_value = Some(value);
        } else if util::isset(mapping, "defaultDiscriminatorValue") {
            discriminator_value = Some(util::get(mapping, "defaultDiscriminatorValue"));
        }
        if let Some(value) = discriminator_value {
            let text = util::to_string(&value)?;
            let map = util::array(mapping, "discriminatorMap");
            return Ok(match map.get(&Key::from(text.clone())) {
                Some(class) if !class.is_null() => {
                    util::to_string(class)?.to_string_lossy().into_owned()
                }
                _ => text.to_string_lossy().into_owned(),
            });
        }
        let target = util::string(mapping, "targetDocument").unwrap_or_default();
        let class = self.get_class_metadata(&target)?;
        let (field, default, map) = {
            let info = class.read();
            (
                info.discriminator_field.clone(),
                info.default_discriminator_value.clone(),
                info.discriminator_map.clone(),
            )
        };
        let mut discriminator_value = None;
        if let Some(field) = field
            && let Some(value) = data_field(&field)
        {
            discriminator_value = Some(value);
        } else if let Some(default) = default {
            discriminator_value = Some(Value::from(default.as_str()));
        }
        if let Some(value) = discriminator_value {
            let text = util::to_string(&value)?;
            return Ok(match map.get(&Key::from(text.clone())) {
                Some(class) if !class.is_null() => {
                    util::to_string(class)?.to_string_lossy().into_owned()
                }
                _ => text.to_string_lossy().into_owned(),
            });
        }
        Ok(target)
    }

    /// `initializeObject($obj)`: loads a lazy document.
    pub fn initialize_object(&self, object: &Object) -> Result<(), Thrown> {
        self.unit_of_work.initialize_object(object)
    }

    /// `isUninitializedObject($obj)`: whether it is a document that is
    /// still lazy.
    pub fn is_uninitialized_object(&self, value: &Value) -> bool {
        self.unit_of_work.is_uninitialized_object(value)
    }
}

impl ObjectManager for DocumentManager {
    fn find(&self, class_name: &str, id: &Value) -> Result<Option<Object>, Thrown> {
        Self::find(self, class_name, id)
    }

    fn persist(&self, object: &Object) -> Result<(), Thrown> {
        Self::persist(self, object)
    }

    fn remove(&self, object: &Object) -> Result<(), Thrown> {
        Self::remove(self, object)
    }

    fn clear(&self) -> Result<(), Thrown> {
        Self::clear(self)
    }

    fn detach(&self, object: &Object) -> Result<(), Thrown> {
        Self::detach(self, object)
    }

    fn refresh(&self, object: &Object) -> Result<(), Thrown> {
        Self::refresh(self, object)
    }

    fn flush(&self) -> Result<(), Thrown> {
        Self::flush(self)
    }

    fn get_repository(&self, class_name: &str) -> Result<Arc<dyn ObjectRepository>, Thrown> {
        Ok(Self::get_repository(self, class_name)?)
    }

    fn get_class_metadata(
        &self,
        class_name: &str,
    ) -> Result<Arc<dyn PersistenceClassMetadata>, Thrown> {
        Ok(Self::get_class_metadata(self, class_name)?)
    }

    fn get_metadata_factory(&self) -> Arc<dyn PersistenceClassMetadataFactory> {
        self.metadata_factory.clone()
    }

    fn initialize_object(&self, obj: &Object) -> Result<(), Thrown> {
        Self::initialize_object(self, obj)
    }

    fn is_uninitialized_object(&self, value: &Value) -> bool {
        Self::is_uninitialized_object(self, value)
    }

    fn contains(&self, object: &Object) -> bool {
        Self::contains(self, object)
    }

    fn into_any(self: Arc<Self>) -> Option<Box<dyn Any + Send + Sync>> {
        Some(Box::new(self))
    }
}

/// `$manager instanceof DocumentManager ? $manager : null` for a
/// persistence `ObjectManager` (from a `ManagerRegistry`).
pub fn document_manager_of(manager: Arc<dyn ObjectManager>) -> Option<Arc<DocumentManager>> {
    manager
        .into_any()?
        .downcast::<Arc<DocumentManager>>()
        .ok()
        .map(|dm| *dm)
}

/// The database, collection or bucket of a class, in the order of first use.
fn of_class<T: Clone>(values: &Mutex<Vec<(String, T)>>, class: &str) -> Option<T> {
    values
        .lock()
        .ignore_poison()
        .iter()
        .find(|(name, _)| name == class)
        .map(|(_, value)| value.clone())
}

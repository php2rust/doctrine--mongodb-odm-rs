//! `Doctrine\ODM\MongoDB\Configuration`: the document manager's settings.
//!
//! The proxy, hydrator and persistent collection settings are kept (the
//! bundle sets them) but unused: the port has no generated classes (see
//! the crate's README). Not ported: encryption (KMS providers), filters
//! and the metadata cache.
//!
//! Upstream: doctrine/mongodb-odm src/Configuration.php

#![expect(
    clippy::disallowed_types,
    reason = "the mapping driver is shared with the metadata factory"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::WriteConcern;

use crate::repository::{DefaultRepositoryFactory, DocumentRepository, RepositoryFactory};

/// `Configuration::AUTOGENERATE_NEVER`.
pub const AUTOGENERATE_NEVER: i64 = 0;
/// `Configuration::AUTOGENERATE_ALWAYS`.
pub const AUTOGENERATE_ALWAYS: i64 = 1;
/// `Configuration::AUTOGENERATE_FILE_NOT_EXISTS`.
pub const AUTOGENERATE_FILE_NOT_EXISTS: i64 = 2;
/// `Configuration::AUTOGENERATE_EVAL`.
pub const AUTOGENERATE_EVAL: i64 = 3;
/// `Configuration::AUTOGENERATE_FILE_NOT_EXISTS_OR_CHANGED`.
pub const AUTOGENERATE_FILE_NOT_EXISTS_OR_CHANGED: i64 = 4;

/// `Configuration`.
#[derive(Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's configuration flags, one setter each"
)]
pub struct Configuration {
    metadata_driver_impl: Option<Arc<dyn MappingDriver>>,
    default_db: Option<String>,
    default_commit_options: Option<PhpArray>,
    proxy_dir: Option<String>,
    proxy_namespace: Option<String>,
    auto_generate_proxy_classes: i64,
    hydrator_dir: Option<String>,
    hydrator_namespace: Option<String>,
    auto_generate_hydrator_classes: i64,
    persistent_collection_dir: Option<String>,
    persistent_collection_namespace: Option<String>,
    auto_generate_persistent_collection_classes: i64,
    use_transactional_flush: bool,
    lazy_ghost_object: bool,
    native_lazy_object: bool,
    default_document_repository_class_name: Option<String>,
    repository_factory: Option<Arc<dyn RepositoryFactory>>,
}

impl fmt::Debug for Configuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Configuration")
            .field("default_db", &self.default_db)
            .field("proxy_dir", &self.proxy_dir)
            .field("hydrator_dir", &self.hydrator_dir)
            .finish_non_exhaustive()
    }
}

impl Configuration {
    /// `new Configuration()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `getDriverOptions()`: the driver name the client reports
    /// (automatic encryption is not ported).
    #[expect(
        clippy::unused_self,
        reason = "upstream reads the encryption settings here"
    )]
    pub fn get_driver_options(&self) -> PhpArray {
        let mut driver = PhpArray::new();
        driver.insert("name", Value::from("doctrine-odm"));
        driver.insert("version", Value::from(env!("CARGO_PKG_VERSION")));
        let mut options = PhpArray::new();
        options.insert("driver", Value::Array(driver));
        options
    }

    /// `setMetadataDriverImpl($driverImpl)`.
    pub fn set_metadata_driver_impl(&mut self, driver_impl: Arc<dyn MappingDriver>) {
        self.metadata_driver_impl = Some(driver_impl);
    }

    /// `getMetadataDriverImpl()`.
    pub fn get_metadata_driver_impl(&self) -> Option<Arc<dyn MappingDriver>> {
        self.metadata_driver_impl.clone()
    }

    /// `setDefaultDB($defaultDB)`.
    pub fn set_default_db(&mut self, default_db: &str) {
        self.default_db = Some(default_db.to_owned());
    }

    /// `getDefaultDB()`.
    pub fn get_default_db(&self) -> Option<&str> {
        self.default_db.as_deref()
    }

    /// `getDefaultCommitOptions()`: `['writeConcern' => new
    /// WriteConcern(1)]` unless set.
    pub fn get_default_commit_options(&self) -> PhpArray {
        self.default_commit_options.clone().unwrap_or_else(|| {
            let mut options = PhpArray::new();
            if let Ok(write_concern) = WriteConcern::new(&Value::Int(1), None, None) {
                options.insert("writeConcern", write_concern.object());
            }
            options
        })
    }

    /// `setDefaultCommitOptions($defaultCommitOptions)`.
    pub fn set_default_commit_options(&mut self, options: PhpArray) {
        self.default_commit_options = Some(options);
    }

    /// `setProxyDir($dir)`.
    pub fn set_proxy_dir(&mut self, dir: &str) {
        self.proxy_dir = Some(dir.to_owned());
    }

    /// `getProxyDir()`.
    pub fn get_proxy_dir(&self) -> Option<&str> {
        self.proxy_dir.as_deref()
    }

    /// `setProxyNamespace($ns)`.
    pub fn set_proxy_namespace(&mut self, ns: &str) {
        self.proxy_namespace = Some(ns.to_owned());
    }

    /// `getProxyNamespace()`.
    pub fn get_proxy_namespace(&self) -> Option<&str> {
        self.proxy_namespace.as_deref()
    }

    /// `setAutoGenerateProxyClasses($mode)`.
    pub const fn set_auto_generate_proxy_classes(&mut self, mode: i64) {
        self.auto_generate_proxy_classes = mode;
    }

    /// `getAutoGenerateProxyClasses()`.
    pub const fn get_auto_generate_proxy_classes(&self) -> i64 {
        self.auto_generate_proxy_classes
    }

    /// `setHydratorDir($dir)`.
    pub fn set_hydrator_dir(&mut self, dir: &str) {
        self.hydrator_dir = Some(dir.to_owned());
    }

    /// `getHydratorDir()`.
    pub fn get_hydrator_dir(&self) -> Option<&str> {
        self.hydrator_dir.as_deref()
    }

    /// `setHydratorNamespace($ns)`.
    pub fn set_hydrator_namespace(&mut self, ns: &str) {
        self.hydrator_namespace = Some(ns.to_owned());
    }

    /// `getHydratorNamespace()`.
    pub fn get_hydrator_namespace(&self) -> Option<&str> {
        self.hydrator_namespace.as_deref()
    }

    /// `setAutoGenerateHydratorClasses($mode)`.
    pub const fn set_auto_generate_hydrator_classes(&mut self, mode: i64) {
        self.auto_generate_hydrator_classes = mode;
    }

    /// `getAutoGenerateHydratorClasses()`.
    pub const fn get_auto_generate_hydrator_classes(&self) -> i64 {
        self.auto_generate_hydrator_classes
    }

    /// `setPersistentCollectionDir($dir)`.
    pub fn set_persistent_collection_dir(&mut self, dir: &str) {
        self.persistent_collection_dir = Some(dir.to_owned());
    }

    /// `getPersistentCollectionDir()`.
    pub fn get_persistent_collection_dir(&self) -> Option<&str> {
        self.persistent_collection_dir.as_deref()
    }

    /// `setPersistentCollectionNamespace($ns)`.
    pub fn set_persistent_collection_namespace(&mut self, ns: &str) {
        self.persistent_collection_namespace = Some(ns.to_owned());
    }

    /// `getPersistentCollectionNamespace()`.
    pub fn get_persistent_collection_namespace(&self) -> Option<&str> {
        self.persistent_collection_namespace.as_deref()
    }

    /// `setAutoGeneratePersistentCollectionClasses($mode)`.
    pub const fn set_auto_generate_persistent_collection_classes(&mut self, mode: i64) {
        self.auto_generate_persistent_collection_classes = mode;
    }

    /// `getAutoGeneratePersistentCollectionClasses()`.
    pub const fn get_auto_generate_persistent_collection_classes(&self) -> i64 {
        self.auto_generate_persistent_collection_classes
    }

    /// `setUseTransactionalFlush($useTransactionalFlush)`.
    pub const fn set_use_transactional_flush(&mut self, flag: bool) {
        self.use_transactional_flush = flag;
    }

    /// `isTransactionalFlushEnabled()`.
    pub const fn is_transactional_flush_enabled(&self) -> bool {
        self.use_transactional_flush
    }

    /// `setUseLazyGhostObject($flag)`: `LogicException` when native lazy
    /// objects are enabled.
    pub fn set_use_lazy_ghost_object(&mut self, flag: bool) -> Result<(), Thrown> {
        if self.native_lazy_object {
            return Err(Thrown::new(
                "LogicException",
                "Cannot enable or disable LazyGhostObject when native lazy objects are enabled.",
                0,
            ));
        }
        self.lazy_ghost_object = flag;
        Ok(())
    }

    /// `isLazyGhostObjectEnabled()`.
    pub const fn is_lazy_ghost_object_enabled(&self) -> bool {
        self.lazy_ghost_object && !self.native_lazy_object
    }

    /// `setUseNativeLazyObject($nativeLazyObject)`.
    pub const fn set_use_native_lazy_object(&mut self, flag: bool) {
        self.native_lazy_object = flag;
    }

    /// `isNativeLazyObjectEnabled()`.
    pub const fn is_native_lazy_object_enabled(&self) -> bool {
        self.native_lazy_object
    }

    /// `setDefaultDocumentRepositoryClassName($className)`:
    /// `MongoDBException::invalidDocumentRepository()` unless the class
    /// extends `DocumentRepository`.
    pub fn set_default_document_repository_class_name(
        &mut self,
        class_name: &str,
    ) -> Result<(), Thrown> {
        DocumentRepository::check_class(class_name)?;
        self.default_document_repository_class_name = Some(class_name.to_owned());
        Ok(())
    }

    /// `getDefaultDocumentRepositoryClassName()`.
    pub fn get_default_document_repository_class_name(&self) -> &str {
        self.default_document_repository_class_name
            .as_deref()
            .unwrap_or(DocumentRepository::CLASS)
    }

    /// `setRepositoryFactory($repositoryFactory)`.
    pub fn set_repository_factory(&mut self, repository_factory: Arc<dyn RepositoryFactory>) {
        self.repository_factory = Some(repository_factory);
    }

    /// `getRepositoryFactory()`: a `DefaultRepositoryFactory` unless set.
    pub fn get_repository_factory(&self) -> Arc<dyn RepositoryFactory> {
        self.repository_factory
            .clone()
            .unwrap_or_else(|| Arc::new(DefaultRepositoryFactory::new()))
    }
}

//! `Doctrine\ODM\MongoDB\Configuration`: the document manager's settings.
//!
//! The proxy and hydrator settings are kept (the bundle sets them) but
//! unused: the port has no generated classes (see the crate's README).
//!
//! Upstream: doctrine/mongodb-odm src/Configuration.php

#![expect(
    clippy::disallowed_types,
    reason = "the mapping driver is shared with the metadata factory"
)]

use std::fmt;
use std::sync::{Arc, OnceLock};

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_persistence::cache::CacheItemPool;
use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::WriteConcern;

use crate::persistent_collection::factory::{
    DefaultPersistentCollectionFactory, PersistentCollectionFactory,
};
use crate::persistent_collection::generator::{
    DefaultPersistentCollectionGenerator, PersistentCollectionGenerator,
};
use crate::query::FilterClass;
use crate::repository::{DefaultRepositoryFactory, DocumentRepository, RepositoryFactory};
use crate::{deprecation, mongodb_exception, util};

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
    default_grid_fs_repository_class_name: Option<String>,
    repository_factory: Option<Arc<dyn RepositoryFactory>>,
    document_namespaces: Vec<(String, String)>,
    filters: Vec<(String, FilterClass)>,
    metadata_cache: Option<Arc<dyn CacheItemPool>>,
    persistent_collection_factory: OnceLock<Arc<dyn PersistentCollectionFactory>>,
    persistent_collection_generator: OnceLock<Arc<dyn PersistentCollectionGenerator>>,
    kms_provider: Option<PhpArray>,
    default_master_key: Option<PhpArray>,
    auto_encryption: PhpArray,
    no_search_index_check: bool,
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

    /// `getDriverOptions()`: the driver name that the client reports, and
    /// the automatic encryption.
    pub fn get_driver_options(&self) -> PhpArray {
        let mut driver = PhpArray::new();
        driver.insert("name", Value::from("doctrine-odm"));
        driver.insert("version", Value::from(env!("CARGO_PKG_VERSION")));
        let mut options = PhpArray::new();
        options.insert("driver", Value::Array(driver));
        if let Some(provider) = &self.kms_provider {
            options.insert(
                "autoEncryption",
                Value::Array(self.get_auto_encryption_options(provider)),
            );
        }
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
    pub fn set_default_commit_options(&mut self, options: PhpArray) -> Result<(), Thrown> {
        for option in deprecation::WRITE_OPTIONS {
            if options.contains_key(&Key::from(option)) {
                deprecation::trigger(
                    "2.6",
                    &format!(
                        "The \"{option}\" commit option used in the configuration is deprecated."
                    ),
                )?;
            }
        }
        self.default_commit_options = Some(options);
        Ok(())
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

    /// `addDocumentNamespace($alias, $namespace)`.
    pub fn add_document_namespace(&mut self, alias: &str, namespace: &str) -> Result<(), Thrown> {
        deprecation::trigger(
            "2.3",
            &format!(
                "Document short namespace aliases such as \"{alias}\" are deprecated, use ::class constant instead."
            ),
        )?;
        self.document_namespaces.retain(|(known, _)| known != alias);
        self.document_namespaces
            .push((alias.to_owned(), namespace.to_owned()));
        Ok(())
    }

    /// `getDocumentNamespace($documentNamespaceAlias)`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` for an alias that is not known.
    pub fn get_document_namespace(&self, alias: &str) -> Result<&str, Thrown> {
        deprecation::trigger(
            "2.3",
            &format!(
                "Document short namespace aliases such as \"{alias}\" are deprecated, use ::class constant instead."
            ),
        )?;
        self.document_namespaces
            .iter()
            .find(|(known, _)| known == alias)
            .map(|(_, namespace)| namespace.trim_matches('\\'))
            .ok_or_else(|| mongodb_exception::unknown_document_namespace(alias))
    }

    /// `getDocumentNamespaces()`: `(alias, namespace)`.
    pub fn get_document_namespaces(&self) -> Result<&[(String, String)], Thrown> {
        deprecation::trigger(
            "2.3",
            "Document short namespace aliases are deprecated, use ::class constant instead.",
        )?;
        Ok(&self.document_namespaces)
    }

    /// `setDocumentNamespaces($documentNamespaces)`.
    pub fn set_document_namespaces(
        &mut self,
        document_namespaces: Vec<(String, String)>,
    ) -> Result<(), Thrown> {
        deprecation::trigger(
            "2.3",
            "Document short namespace aliases are deprecated, use ::class constant instead.",
        )?;
        self.document_namespaces = document_namespaces;
        Ok(())
    }

    /// `addFilter($name, $className, $parameters)`.
    pub fn add_filter(&mut self, name: &str, filter: FilterClass) {
        self.filters.retain(|(known, _)| known != name);
        self.filters.push((name.to_owned(), filter));
    }

    /// The filter with this name.
    pub fn get_filter(&self, name: &str) -> Option<&FilterClass> {
        self.filters
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, filter)| filter)
    }

    /// `getFilterClassName($name)`.
    pub fn get_filter_class_name(&self, name: &str) -> Option<&str> {
        self.get_filter(name)
            .map(|filter| filter.class_name.as_str())
    }

    /// `getFilterParameters($name)`.
    pub fn get_filter_parameters(&self, name: &str) -> PhpArray {
        self.get_filter(name)
            .map_or_default(|filter| filter.parameters.clone())
    }

    /// `setDefaultGridFSRepositoryClassName($className)`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` for a class that is not a `GridFSRepository`.
    pub fn set_default_grid_fs_repository_class_name(
        &mut self,
        class_name: &str,
    ) -> Result<(), Thrown> {
        DocumentRepository::check_grid_fs_class(class_name)?;
        self.default_grid_fs_repository_class_name = Some(class_name.to_owned());
        Ok(())
    }

    /// `getDefaultGridFSRepositoryClassName()`.
    pub fn get_default_grid_fs_repository_class_name(&self) -> &str {
        self.default_grid_fs_repository_class_name
            .as_deref()
            .unwrap_or(DocumentRepository::DEFAULT_GRID_FS_CLASS)
    }

    /// `setMetadataCache($cache)`.
    pub fn set_metadata_cache(&mut self, cache: Arc<dyn CacheItemPool>) {
        self.metadata_cache = Some(cache);
    }

    /// `getMetadataCache()`.
    pub fn get_metadata_cache(&self) -> Option<Arc<dyn CacheItemPool>> {
        self.metadata_cache.clone()
    }

    /// `setPersistentCollectionFactory($persistentCollectionFactory)`.
    pub fn set_persistent_collection_factory(
        &mut self,
        factory: Arc<dyn PersistentCollectionFactory>,
    ) {
        self.persistent_collection_factory = OnceLock::from(factory);
    }

    /// `getPersistentCollectionFactory()`: a
    /// `DefaultPersistentCollectionFactory` unless set.
    pub fn get_persistent_collection_factory(&self) -> Arc<dyn PersistentCollectionFactory> {
        self.persistent_collection_factory
            .get_or_init(|| Arc::new(DefaultPersistentCollectionFactory))
            .clone()
    }

    /// `setPersistentCollectionGenerator($persistentCollectionGenerator)`.
    pub fn set_persistent_collection_generator(
        &mut self,
        generator: Arc<dyn PersistentCollectionGenerator>,
    ) {
        self.persistent_collection_generator = OnceLock::from(generator);
    }

    /// `getPersistentCollectionGenerator()`: a
    /// `DefaultPersistentCollectionGenerator` unless set.
    ///
    /// # Errors
    ///
    /// `ConfigurationException` without a directory or a namespace.
    pub fn get_persistent_collection_generator(
        &self,
    ) -> Result<Arc<dyn PersistentCollectionGenerator>, Thrown> {
        if let Some(generator) = self.persistent_collection_generator.get() {
            return Ok(generator.clone());
        }
        let dir = self
            .get_persistent_collection_dir()
            .ok_or_else(mongodb_exception::persistent_collection_dir_missing)?;
        let namespace = self
            .get_persistent_collection_namespace()
            .ok_or_else(mongodb_exception::persistent_collection_namespace_missing)?;
        Ok(self
            .persistent_collection_generator
            .get_or_init(|| Arc::new(DefaultPersistentCollectionGenerator::new(dir, namespace)))
            .clone())
    }

    /// `setKmsProvider($kmsProvider)`: `['type' => 'aws', ...$options]`.
    ///
    /// # Errors
    ///
    /// `ConfigurationException` without a type that is a string.
    pub fn set_kms_provider(&mut self, kms_provider: PhpArray) -> Result<(), Thrown> {
        match util::get(&kms_provider, "type") {
            Value::Null => Err(mongodb_exception::kms_provider_type_required()),
            Value::String(_) => {
                self.kms_provider = Some(kms_provider);
                Ok(())
            }
            _ => Err(mongodb_exception::kms_provider_type_must_be_string()),
        }
    }

    /// `setDefaultMasterKey($masterKey)`.
    pub fn set_default_master_key(&mut self, master_key: Option<PhpArray>) {
        self.default_master_key = master_key;
    }

    /// `setAutoEncryption($options)`.
    ///
    /// # Errors
    ///
    /// `ConfigurationException` for the option `kmsProviders`.
    pub fn set_auto_encryption(&mut self, options: PhpArray) -> Result<(), Thrown> {
        if util::isset(&options, "kmsProviders") {
            return Err(mongodb_exception::kms_providers_option_must_use_setter());
        }
        self.auto_encryption = options;
        Ok(())
    }

    /// `getDefaultKmsProvider()`: the type of the provider.
    pub fn get_default_kms_provider(&self) -> Option<String> {
        self.kms_provider
            .as_ref()
            .and_then(|provider| util::string(provider, "type"))
    }

    /// `getDefaultMasterKey()`.
    ///
    /// # Errors
    ///
    /// `ConfigurationException` for a provider that needs a master key when
    /// there is none.
    pub fn get_default_master_key(&self) -> Result<Option<PhpArray>, Thrown> {
        match self.get_default_kms_provider() {
            None => Ok(None),
            Some(provider) if provider == "local" => Ok(None),
            Some(provider) => self
                .default_master_key
                .clone()
                .map(Some)
                .ok_or_else(|| mongodb_exception::master_key_required(&provider)),
        }
    }

    /// `getClientEncryptionOptions()`.
    ///
    /// # Errors
    ///
    /// `ConfigurationException` without a KMS provider.
    pub fn get_client_encryption_options(&self) -> Result<PhpArray, Thrown> {
        let provider = self
            .kms_provider
            .as_ref()
            .ok_or_else(mongodb_exception::client_encryption_options_not_set)?;
        let mut options = PhpArray::new();
        for (key, value) in self.get_auto_encryption_options(provider).iter() {
            if [
                "keyVaultClient",
                "keyVaultNamespace",
                "kmsProviders",
                "tlsOptions",
            ]
            .contains(&util::key_string(key).as_str())
            {
                options.insert(key.clone(), value.clone());
            }
        }
        Ok(options)
    }

    fn get_auto_encryption_options(&self, provider: &PhpArray) -> PhpArray {
        let name = util::string(provider, "type").unwrap_or_default();
        let mut provider = provider.clone();
        provider.remove(&Key::from("type"));
        // To use "Automatic Credentials", the provider options must be an
        // empty document.
        let provider = if provider.is_empty() {
            StdClass::object(PhpArray::new())
        } else {
            Value::Array(provider)
        };
        let mut providers = PhpArray::new();
        providers.insert(name.as_str(), provider);
        let options = php_array! {
            "kmsProviders" => providers,
            "keyVaultNamespace" => format!("{}.datakeys", self.get_default_db().unwrap_or_default()),
        };
        PhpArray::merge(&[&options, &self.auto_encryption])
    }

    /// `setAssertSearchIndexExistsForEmptyResult($enabled)`.
    pub const fn set_assert_search_index_exists_for_empty_result(&mut self, enabled: bool) {
        self.no_search_index_check = !enabled;
    }

    /// `assertSearchIndexExistsForEmptyResult()`: `true` unless set.
    pub const fn assert_search_index_exists_for_empty_result(&self) -> bool {
        !self.no_search_index_check
    }
}

//! The getters and setters of `ClassMetadata` that only read or write one
//! property.
//!
//! Upstream: none

#![expect(clippy::disallowed_types, reason = "the generator is shared")]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::id::IdGenerator;
use crate::mapping::class_metadata::{
    ClassMetadataInfo, GENERATOR_TYPE_AUTO, GENERATOR_TYPE_NONE, GENERATOR_TYPE_UUID,
    INHERITANCE_TYPE_COLLECTION_PER_CLASS, INHERITANCE_TYPE_NONE,
};

impl ClassMetadataInfo {
    /// `setIdentifier($identifier)`.
    pub fn set_identifier(&mut self, identifier: Option<&str>) {
        self.identifier = identifier.map(str::to_owned);
    }

    /// `setInheritanceType($type)`.
    pub const fn set_inheritance_type(&mut self, r#type: i64) {
        self.inheritance_type = r#type;
    }

    /// `isInheritanceTypeNone()`.
    pub const fn is_inheritance_type_none(&self) -> bool {
        self.inheritance_type == INHERITANCE_TYPE_NONE
    }

    /// `isInheritanceTypeCollectionPerClass()`.
    pub const fn is_inheritance_type_collection_per_class(&self) -> bool {
        self.inheritance_type == INHERITANCE_TYPE_COLLECTION_PER_CLASS
    }

    /// `setLifecycleCallbacks($callbacks)`: event => methods.
    pub fn set_lifecycle_callbacks(&mut self, callbacks: Vec<(String, Vec<String>)>) {
        self.lifecycle_callbacks = callbacks;
    }

    /// `setAlsoLoadMethods($methods)`: method => fields.
    pub fn set_also_load_methods(&mut self, methods: Vec<(String, Vec<String>)>) {
        self.also_load_methods = methods;
    }

    /// `getIndexes()`.
    pub fn get_indexes(&self) -> &[PhpArray] {
        &self.indexes
    }

    /// `hasIndexes()`.
    pub const fn has_indexes(&self) -> bool {
        !self.indexes.is_empty()
    }

    /// `getSearchIndexes()`.
    pub fn get_search_indexes(&self) -> &[PhpArray] {
        &self.search_indexes
    }

    /// `hasSearchIndexes()`.
    pub const fn has_search_indexes(&self) -> bool {
        !self.search_indexes.is_empty()
    }

    /// `getShardKey()`.
    pub const fn get_shard_key(&self) -> &PhpArray {
        &self.shard_key
    }

    /// `getValidator()`.
    pub const fn get_validator(&self) -> &Value {
        &self.validator
    }

    /// `setValidator($validator)`.
    pub fn set_validator(&mut self, validator: Value) {
        self.validator = validator;
    }

    /// `getValidationAction()`.
    pub fn get_validation_action(&self) -> &str {
        &self.validation_action
    }

    /// `setValidationAction($validationAction)`.
    pub fn set_validation_action(&mut self, validation_action: &str) {
        validation_action.clone_into(&mut self.validation_action);
    }

    /// `getValidationLevel()`.
    pub fn get_validation_level(&self) -> &str {
        &self.validation_level
    }

    /// `setValidationLevel($validationLevel)`.
    pub fn set_validation_level(&mut self, validation_level: &str) {
        validation_level.clone_into(&mut self.validation_level);
    }

    /// `setReadPreference($readPreference, $tags)`.
    pub fn set_read_preference(&mut self, read_preference: Option<&str>, tags: PhpArray) {
        self.read_preference = read_preference.map(str::to_owned);
        self.read_preference_tags = tags;
    }

    /// `setWriteConcern($writeConcern)`.
    pub fn set_write_concern(&mut self, write_concern: Value) {
        self.write_concern = write_concern;
    }

    /// `getWriteConcern()`.
    pub const fn get_write_concern(&self) -> &Value {
        &self.write_concern
    }

    /// `hasWriteConcern()`.
    pub const fn has_write_concern(&self) -> bool {
        !self.write_concern.is_null()
    }

    /// `setChangeTrackingPolicy($policy)`.
    pub const fn set_change_tracking_policy(&mut self, policy: i64) {
        self.change_tracking_policy = policy;
    }

    /// `setDatabase($db)`.
    pub fn set_database(&mut self, db: Option<&str>) {
        self.db = db.map(str::to_owned);
    }

    /// `setChunkSizeBytes($chunkSizeBytes)`.
    pub const fn set_chunk_size_bytes(&mut self, chunk_size_bytes: i64) {
        self.chunk_size_bytes = Some(chunk_size_bytes);
    }

    /// `getCollectionCapped()`.
    pub const fn get_collection_capped(&self) -> bool {
        self.collection_capped
    }

    /// `setCollectionCapped($bool)`.
    pub const fn set_collection_capped(&mut self, capped: bool) {
        self.collection_capped = capped;
    }

    /// `getCollectionSize()`.
    pub const fn get_collection_size(&self) -> Option<i64> {
        self.collection_size
    }

    /// `setCollectionSize($size)`.
    pub const fn set_collection_size(&mut self, size: i64) {
        self.collection_size = Some(size);
    }

    /// `getCollectionMax()`.
    pub const fn get_collection_max(&self) -> Option<i64> {
        self.collection_max
    }

    /// `setCollectionMax($max)`.
    pub const fn set_collection_max(&mut self, max: i64) {
        self.collection_max = Some(max);
    }

    /// `setIdGenerator($generator)`.
    #[expect(
        clippy::disallowed_types,
        reason = "the metadata shares its generator with PHP code"
    )]
    pub fn set_id_generator(&mut self, generator: Arc<dyn IdGenerator>) {
        self.id_generator = Some(generator);
    }

    /// `setIdGeneratorType($generatorType)`.
    pub const fn set_id_generator_type(&mut self, generator_type: i64) {
        self.generator_type = generator_type;
    }

    /// `setIdGeneratorOptions($generatorOptions)`.
    pub fn set_id_generator_options(&mut self, generator_options: PhpArray) {
        self.generator_options = generator_options;
    }

    /// `isIdGeneratorAuto()`.
    pub const fn is_id_generator_auto(&self) -> bool {
        self.generator_type == GENERATOR_TYPE_AUTO
    }

    /// `isIdGeneratorUuid()`.
    pub const fn is_id_generator_uuid(&self) -> bool {
        self.generator_type == GENERATOR_TYPE_UUID
    }

    /// `isIdGeneratorNone()`.
    pub const fn is_id_generator_none(&self) -> bool {
        self.generator_type == GENERATOR_TYPE_NONE
    }

    /// `setVersioned($bool)`.
    pub const fn set_versioned(&mut self, versioned: bool) {
        self.is_versioned = versioned;
    }

    /// `setVersionField($versionField)`.
    pub fn set_version_field(&mut self, version_field: Option<&str>) {
        self.version_field = version_field.map(str::to_owned);
    }

    /// `setLockable($bool)`.
    pub const fn set_lockable(&mut self, lockable: bool) {
        self.is_lockable = lockable;
    }

    /// `setLockField($lockField)`.
    pub fn set_lock_field(&mut self, lock_field: &str) {
        self.lock_field = Some(lock_field.to_owned());
    }

    /// `markReadOnly()`.
    pub const fn mark_read_only(&mut self) {
        self.is_read_only = true;
    }

    /// `getRootClass()`.
    pub fn get_root_class(&self) -> Option<&str> {
        self.root_class.as_deref()
    }

    /// `isView()`.
    pub const fn is_view(&self) -> bool {
        self.is_view
    }
}

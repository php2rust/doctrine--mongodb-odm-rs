//! `Doctrine\ODM\MongoDB\Mapping\ClassMetadata`: how a document class maps
//! to a MongoDB collection.
//!
//! Field mappings are PHP arrays, as upstream's are, keyed as upstream's
//! (`fieldName`, `name`, `type`, `association`, `isCascadePersist`, ...),
//! in mapping order. The state sits behind a lock: the factory and the
//! driver fill it in ([`ClassMetadata::write`]); everything after reads it.
//!
//! `isAssociationInverseSide()` throws `BadMethodCallException` upstream;
//! the persistence trait's `is_association_inverse_side()` returns a
//! `bool`, so it answers `false`.
//!
//! Upstream: doctrine/mongodb-odm src/Mapping/ClassMetadata.php src/Utility/CollectionHelper.php

#![expect(
    clippy::disallowed_types,
    reason = "accessors and generators are shared with subclasses' metadata, as upstream's objects are"
)]

use std::collections::HashMap;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use php2rs_compatibility_tools::value::object::EnumCase;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_persistence::php_reflection::{self, ReflectionClass};

use crate::id::IdGenerator;
use crate::mapping::legacy_reflection_fields::LegacyReflectionFields;
use crate::mapping::mapping_exception;
use crate::mapping::property_accessors::{self, Accessor};
use crate::object::{self, Call, DocumentObject};
use crate::poison::IgnorePoison;
use crate::uuid::{UUID_V1, UUID_V4, UUID_V7};
use crate::{deprecation, mongodb_exception, types, util};

/// `ClassMetadata::GENERATOR_TYPE_AUTO`.
pub const GENERATOR_TYPE_AUTO: i64 = 1;
/// `ClassMetadata::GENERATOR_TYPE_INCREMENT`.
pub const GENERATOR_TYPE_INCREMENT: i64 = 2;
/// `ClassMetadata::GENERATOR_TYPE_UUID`.
pub const GENERATOR_TYPE_UUID: i64 = 3;
/// `ClassMetadata::GENERATOR_TYPE_ALNUM`.
pub const GENERATOR_TYPE_ALNUM: i64 = 4;
/// `ClassMetadata::GENERATOR_TYPE_CUSTOM`.
pub const GENERATOR_TYPE_CUSTOM: i64 = 5;
/// `ClassMetadata::GENERATOR_TYPE_NONE`.
pub const GENERATOR_TYPE_NONE: i64 = 6;

/// `ClassMetadata::DEFAULT_DISCRIMINATOR_FIELD`.
pub const DEFAULT_DISCRIMINATOR_FIELD: &str = "_doctrine_class_name";

/// `ClassMetadata::REFERENCE_ONE`.
pub const REFERENCE_ONE: i64 = 1;
/// `ClassMetadata::REFERENCE_MANY`.
pub const REFERENCE_MANY: i64 = 2;
/// `ClassMetadata::EMBED_ONE`.
pub const EMBED_ONE: i64 = 3;
/// `ClassMetadata::EMBED_MANY`.
pub const EMBED_MANY: i64 = 4;

/// `ClassMetadata::MANY`.
pub const MANY: &str = "many";
/// `ClassMetadata::ONE`.
pub const ONE: &str = "one";

/// `ClassMetadata::REFERENCE_STORE_AS_ID`.
pub const REFERENCE_STORE_AS_ID: &str = "id";
/// `ClassMetadata::REFERENCE_STORE_AS_DB_REF`.
pub const REFERENCE_STORE_AS_DB_REF: &str = "dbRef";
/// `ClassMetadata::REFERENCE_STORE_AS_DB_REF_WITH_DB`.
pub const REFERENCE_STORE_AS_DB_REF_WITH_DB: &str = "dbRefWithDb";
/// `ClassMetadata::REFERENCE_STORE_AS_REF`.
pub const REFERENCE_STORE_AS_REF: &str = "ref";

/// `ClassMetadata::INHERITANCE_TYPE_NONE`.
pub const INHERITANCE_TYPE_NONE: i64 = 1;
/// `ClassMetadata::INHERITANCE_TYPE_SINGLE_COLLECTION`.
pub const INHERITANCE_TYPE_SINGLE_COLLECTION: i64 = 2;
/// `ClassMetadata::INHERITANCE_TYPE_COLLECTION_PER_CLASS`.
pub const INHERITANCE_TYPE_COLLECTION_PER_CLASS: i64 = 3;

/// `ClassMetadata::SCHEMA_VALIDATION_ACTION_ERROR`.
pub const SCHEMA_VALIDATION_ACTION_ERROR: &str = "error";
/// `ClassMetadata::SCHEMA_VALIDATION_ACTION_WARN`.
pub const SCHEMA_VALIDATION_ACTION_WARN: &str = "warn";
/// `ClassMetadata::SCHEMA_VALIDATION_LEVEL_OFF`.
pub const SCHEMA_VALIDATION_LEVEL_OFF: &str = "off";
/// `ClassMetadata::SCHEMA_VALIDATION_LEVEL_STRICT`.
pub const SCHEMA_VALIDATION_LEVEL_STRICT: &str = "strict";
/// `ClassMetadata::SCHEMA_VALIDATION_LEVEL_MODERATE`.
pub const SCHEMA_VALIDATION_LEVEL_MODERATE: &str = "moderate";

/// `ClassMetadata::DEFAULT_SEARCH_INDEX_NAME`.
pub const DEFAULT_SEARCH_INDEX_NAME: &str = "default";
/// `ClassMetadata::VECTOR_SIMILARITY_EUCLIDEAN`.
pub const VECTOR_SIMILARITY_EUCLIDEAN: &str = "euclidean";
/// `ClassMetadata::VECTOR_SIMILARITY_COSINE`.
pub const VECTOR_SIMILARITY_COSINE: &str = "cosine";
/// `ClassMetadata::VECTOR_SIMILARITY_DOT_PRODUCT`.
pub const VECTOR_SIMILARITY_DOT_PRODUCT: &str = "dotProduct";
/// `ClassMetadata::VECTOR_QUANTIZATION_NONE`.
pub const VECTOR_QUANTIZATION_NONE: &str = "none";
/// `ClassMetadata::VECTOR_QUANTIZATION_SCALAR`.
pub const VECTOR_QUANTIZATION_SCALAR: &str = "scalar";
/// `ClassMetadata::VECTOR_QUANTIZATION_BINARY`.
pub const VECTOR_QUANTIZATION_BINARY: &str = "binary";
/// `ClassMetadata::VECTOR_AUTOEMBEDDING_MODALITY_TEXT`.
pub const VECTOR_AUTOEMBEDDING_MODALITY_TEXT: &str = "text";

/// The fields that a `GridFS` file can have.
const ALLOWED_GRIDFS_FIELDS: [&str; 6] = [
    "_id",
    "chunkSize",
    "filename",
    "length",
    "metadata",
    "uploadDate",
];

/// `ClassMetadata::CHANGETRACKING_DEFERRED_IMPLICIT`.
pub const CHANGETRACKING_DEFERRED_IMPLICIT: i64 = 1;
/// `ClassMetadata::CHANGETRACKING_DEFERRED_EXPLICIT`.
pub const CHANGETRACKING_DEFERRED_EXPLICIT: i64 = 2;
/// `ClassMetadata::CHANGETRACKING_NOTIFY`.
pub const CHANGETRACKING_NOTIFY: i64 = 3;

/// `ClassMetadata::STORAGE_STRATEGY_SET`.
pub const STORAGE_STRATEGY_SET: &str = "set";
/// `ClassMetadata::STORAGE_STRATEGY_INCREMENT`.
pub const STORAGE_STRATEGY_INCREMENT: &str = "increment";
/// `ClassMetadata::STORAGE_STRATEGY_PUSH_ALL`.
pub const STORAGE_STRATEGY_PUSH_ALL: &str = "pushAll";
/// `ClassMetadata::STORAGE_STRATEGY_ADD_TO_SET`.
pub const STORAGE_STRATEGY_ADD_TO_SET: &str = "addToSet";
/// `ClassMetadata::STORAGE_STRATEGY_ATOMIC_SET`.
pub const STORAGE_STRATEGY_ATOMIC_SET: &str = "atomicSet";
/// `ClassMetadata::STORAGE_STRATEGY_ATOMIC_SET_ARRAY`.
pub const STORAGE_STRATEGY_ATOMIC_SET_ARRAY: &str = "atomicSetArray";
/// `ClassMetadata::STORAGE_STRATEGY_SET_ARRAY`.
pub const STORAGE_STRATEGY_SET_ARRAY: &str = "setArray";

/// `CollectionHelper::isAtomic($strategy)`.
pub fn is_atomic(strategy: &str) -> bool {
    matches!(
        strategy,
        STORAGE_STRATEGY_ATOMIC_SET | STORAGE_STRATEGY_ATOMIC_SET_ARRAY
    )
}

/// `CollectionHelper::isHash($strategy)`.
pub fn is_hash(strategy: &str) -> bool {
    matches!(strategy, STORAGE_STRATEGY_SET | STORAGE_STRATEGY_ATOMIC_SET)
}

/// `CollectionHelper::isList($strategy)`.
pub fn is_list(strategy: &str) -> bool {
    !is_hash(strategy)
}

/// `CollectionHelper::usesSet($strategy)`.
pub fn uses_set(strategy: &str) -> bool {
    matches!(
        strategy,
        STORAGE_STRATEGY_SET
            | STORAGE_STRATEGY_SET_ARRAY
            | STORAGE_STRATEGY_ATOMIC_SET
            | STORAGE_STRATEGY_ATOMIC_SET_ARRAY
    )
}

/// `Mapping\Attribute\TimeSeries`: the options of a time series
/// collection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeSeries {
    /// `$timeField`.
    pub time_field: String,
    /// `$metaField`.
    pub meta_field: Option<String>,
    /// `$granularity`: the value of `TimeSeries\Granularity`.
    pub granularity: Option<String>,
    /// `$expireAfterSeconds`.
    pub expire_after_seconds: Option<i64>,
    /// `$bucketMaxSpanSeconds`.
    pub bucket_max_span_seconds: Option<i64>,
    /// `$bucketRoundingSeconds`.
    pub bucket_rounding_seconds: Option<i64>,
}

/// The state of a class's metadata: upstream's public properties.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's public flags (isMappedSuperclass, isEmbeddedDocument, ...)"
)]
pub struct ClassMetadataInfo {
    /// `$name`.
    pub name: String,
    /// `$db`.
    pub db: Option<String>,
    /// `$collection`.
    pub collection: String,
    /// `$collectionCapped`.
    pub collection_capped: bool,
    /// `$collectionSize`.
    pub collection_size: Option<i64>,
    /// `$collectionMax`.
    pub collection_max: Option<i64>,
    /// `$readPreference`.
    pub read_preference: Option<String>,
    /// `$readPreferenceTags`.
    pub read_preference_tags: PhpArray,
    /// `$writeConcern`.
    pub write_concern: Value,
    /// `$identifier`.
    pub identifier: Option<String>,
    /// `$indexes`: `['keys' => ..., 'options' => ...]` each.
    pub indexes: Vec<PhpArray>,
    /// `$searchIndexes`: `['definition' => ..., 'name' => ..., 'type' =>
    /// ...]` each.
    pub search_indexes: Vec<PhpArray>,
    /// `$shardKey`: `['keys' => ..., 'options' => ...]`, or empty.
    pub shard_key: PhpArray,
    /// `$validator`: the schema validation, `null` without one.
    pub validator: Value,
    /// `$validationAction`.
    pub validation_action: String,
    /// `$validationLevel`.
    pub validation_level: String,
    /// `$customRepositoryClassName`.
    pub custom_repository_class_name: Option<String>,
    /// `$generatorType`.
    pub generator_type: i64,
    /// `$generatorOptions`.
    pub generator_options: PhpArray,
    /// `$idGenerator`.
    pub id_generator: Option<Arc<dyn IdGenerator>>,
    /// `$fieldMappings`, in mapping order.
    pub field_mappings: Vec<(String, PhpArray)>,
    /// `$associationMappings`, in mapping order.
    pub association_mappings: Vec<(String, PhpArray)>,
    /// `$alsoLoadMethods`: method => fields.
    pub also_load_methods: Vec<(String, Vec<String>)>,
    /// `$lifecycleCallbacks`: event => methods.
    pub lifecycle_callbacks: Vec<(String, Vec<String>)>,
    /// `$discriminatorField`.
    pub discriminator_field: Option<String>,
    /// `$discriminatorMap`: value => class.
    pub discriminator_map: PhpArray,
    /// `$discriminatorValue`.
    pub discriminator_value: Option<Key>,
    /// `$defaultDiscriminatorValue`.
    pub default_discriminator_value: Option<String>,
    /// `$parentClasses`.
    pub parent_classes: Vec<String>,
    /// `$subClasses`.
    pub sub_classes: Vec<String>,
    /// `$rootDocumentName`.
    pub root_document_name: String,
    /// `$inheritanceType`.
    pub inheritance_type: i64,
    /// `$changeTrackingPolicy`.
    pub change_tracking_policy: i64,
    /// `$isMappedSuperclass`.
    pub is_mapped_superclass: bool,
    /// `$isEmbeddedDocument`.
    pub is_embedded_document: bool,
    /// `$isQueryResultDocument`.
    pub is_query_result_document: bool,
    /// `$isView`.
    pub is_view: bool,
    /// `$rootClass`: the document that a view reads.
    pub root_class: Option<String>,
    /// `$isFile`.
    pub is_file: bool,
    /// `$isEncrypted`.
    pub is_encrypted: bool,
    /// `$isReadOnly`.
    pub is_read_only: bool,
    /// `$isVersioned`.
    pub is_versioned: bool,
    /// `$versionField`.
    pub version_field: Option<String>,
    /// `$isLockable`.
    pub is_lockable: bool,
    /// `$lockField`.
    pub lock_field: Option<String>,
    /// `$bucketName`: of a `GridFS` file.
    pub bucket_name: Option<String>,
    /// `$chunkSizeBytes`: of a `GridFS` file.
    pub chunk_size_bytes: Option<i64>,
    /// `$timeSeriesOptions`.
    pub time_series_options: Option<TimeSeries>,
    /// `$propertyAccessors`.
    pub property_accessors: HashMap<String, Accessor>,
}

fn find<'a>(mappings: &'a [(String, PhpArray)], name: &str) -> Option<&'a PhpArray> {
    mappings
        .iter()
        .find(|(known, _)| known == name)
        .map(|(_, m)| m)
}

fn put(mappings: &mut Vec<(String, PhpArray)>, name: &str, mapping: PhpArray) {
    match mappings.iter_mut().find(|(known, _)| known == name) {
        Some(slot) => slot.1 = mapping,
        None => mappings.push((name.to_owned(), mapping)),
    }
}

fn lossy(value: &Value) -> Result<String, Thrown> {
    Ok(util::to_string(value)?.to_string_lossy().into_owned())
}

fn not_an_association(name: &str) -> Thrown {
    mongodb_exception::invalid_argument(format!(
        "Association name expected, '{name}' is not an association."
    ))
}

/// The keys of an index: `asc` and `desc` become `1` and `-1`.
fn directions(keys: &PhpArray) -> PhpArray {
    keys.iter()
        .map(|(key, value)| {
            let direction = match value {
                Value::String(s) if s.as_bytes().eq_ignore_ascii_case(b"asc") => Value::Int(1),
                Value::String(s) if s.as_bytes().eq_ignore_ascii_case(b"desc") => Value::Int(-1),
                other => other.clone(),
            };
            (key.clone(), direction)
        })
        .collect()
}

/// The backing value of an enum's first backed case.
fn enum_backing(enum_type: &str) -> Option<Value> {
    php_reflection::class_info(enum_type)?
        .cases()
        .iter()
        .find_map(|c| {
            c.downcast_ref::<EnumCase>()
                .and_then(|c| c.value().cloned())
        })
}

impl ClassMetadataInfo {
    /// `new ClassMetadata($documentName)`: the collection is the short
    /// class name.
    pub fn new(document_name: &str) -> Result<Self, Thrown> {
        let reflection = ReflectionClass::new(document_name)?;
        let name = reflection.get_name().to_owned();
        Ok(Self {
            collection: reflection.get_short_name().to_owned(),
            root_document_name: name.clone(),
            name,
            db: None,
            collection_capped: false,
            collection_size: None,
            collection_max: None,
            read_preference: None,
            read_preference_tags: PhpArray::new(),
            write_concern: Value::Null,
            identifier: None,
            indexes: Vec::new(),
            search_indexes: Vec::new(),
            shard_key: PhpArray::new(),
            validator: Value::Null,
            validation_action: SCHEMA_VALIDATION_ACTION_ERROR.to_owned(),
            validation_level: SCHEMA_VALIDATION_LEVEL_STRICT.to_owned(),
            custom_repository_class_name: None,
            generator_type: GENERATOR_TYPE_AUTO,
            generator_options: PhpArray::new(),
            id_generator: None,
            field_mappings: Vec::new(),
            association_mappings: Vec::new(),
            also_load_methods: Vec::new(),
            lifecycle_callbacks: Vec::new(),
            discriminator_field: None,
            discriminator_map: PhpArray::new(),
            discriminator_value: None,
            default_discriminator_value: None,
            parent_classes: Vec::new(),
            sub_classes: Vec::new(),
            inheritance_type: INHERITANCE_TYPE_NONE,
            change_tracking_policy: CHANGETRACKING_DEFERRED_IMPLICIT,
            is_mapped_superclass: false,
            is_embedded_document: false,
            is_query_result_document: false,
            is_view: false,
            root_class: None,
            is_file: false,
            is_encrypted: false,
            is_read_only: false,
            is_versioned: false,
            version_field: None,
            is_lockable: false,
            lock_field: None,
            bucket_name: Some("fs".to_owned()),
            chunk_size_bytes: None,
            time_series_options: None,
            property_accessors: HashMap::new(),
        })
    }

    /// `getFieldMapping($fieldName)`: `MappingException::mappingNotFound()`
    /// for an unmapped field.
    pub fn get_field_mapping(&self, field_name: &str) -> Result<&PhpArray, Thrown> {
        find(&self.field_mappings, field_name)
            .ok_or_else(|| mapping_exception::mapping_not_found(&self.name, field_name))
    }

    /// `$this->fieldMappings[$fieldName] ?? null`.
    pub fn field_mapping(&self, field_name: &str) -> Option<&PhpArray> {
        find(&self.field_mappings, field_name)
    }

    /// `$this->associationMappings[$fieldName] ?? null`.
    pub fn association_mapping(&self, field_name: &str) -> Option<&PhpArray> {
        find(&self.association_mappings, field_name)
    }

    /// `getFieldMappingByDbFieldName($dbFieldName)`.
    pub fn get_field_mapping_by_db_field_name(
        &self,
        db_field_name: &str,
    ) -> Result<&PhpArray, Thrown> {
        self.field_mappings
            .iter()
            .map(|(_, m)| m)
            .find(|m| util::string(m, "name").as_deref() == Some(db_field_name))
            .ok_or_else(|| {
                mapping_exception::mapping_not_found_by_db_name(&self.name, db_field_name)
            })
    }

    /// `getIdentifierMapping()`.
    pub fn get_identifier_mapping(&self) -> Result<&PhpArray, Thrown> {
        let identifier = self.identifier.as_deref().unwrap_or_default();
        self.get_field_mapping(identifier)
    }

    /// `setCollection($name)`: a name, or `['name' => ..., 'capped' =>
    /// ..., 'size' => ..., 'max' => ...]`.
    pub fn set_collection(&mut self, name: &Value) -> Result<(), Thrown> {
        if let Value::Array(options) = name {
            if !util::isset(options, "name") {
                return Err(mongodb_exception::invalid_argument(
                    "A name key is required when passing an array to setCollection()",
                ));
            }
            self.collection_capped = util::get(options, "capped").is_truthy();
            self.collection_size = Some(util::int(options, "size").unwrap_or(0));
            self.collection_max = Some(util::int(options, "max").unwrap_or(0));
            self.collection = lossy(&util::get(options, "name"))?;
        } else {
            self.collection = lossy(name)?;
        }
        Ok(())
    }

    /// `setCustomRepositoryClass($repositoryClassName)`.
    pub fn set_custom_repository_class(&mut self, repository_class_name: Option<&str>) {
        if self.is_embedded_document || self.is_query_result_document {
            return;
        }
        self.custom_repository_class_name = repository_class_name.map(str::to_owned);
    }

    /// `addLifecycleCallback($callback, $event)`.
    pub fn add_lifecycle_callback(&mut self, callback: &str, event: &str) {
        match self
            .lifecycle_callbacks
            .iter_mut()
            .find(|(e, _)| e == event)
        {
            Some((_, callbacks)) => {
                if !callbacks.iter().any(|c| c == callback) {
                    callbacks.push(callback.to_owned());
                }
            }
            None => self
                .lifecycle_callbacks
                .push((event.to_owned(), vec![callback.to_owned()])),
        }
    }

    /// `getLifecycleCallbacks($event)`.
    pub fn get_lifecycle_callbacks(&self, event: &str) -> Vec<String> {
        self.lifecycle_callbacks
            .iter()
            .find(|(e, _)| e == event)
            .map_or_default(|(_, c)| c.clone())
    }

    /// `hasLifecycleCallbacks($event)`.
    pub fn has_lifecycle_callbacks(&self, event: &str) -> bool {
        self.lifecycle_callbacks
            .iter()
            .any(|(e, c)| e == event && !c.is_empty())
    }

    /// `registerAlsoLoadMethod($method, $fields)`.
    pub fn register_also_load_method(&mut self, method: &str, fields: Vec<String>) {
        match self.also_load_methods.iter_mut().find(|(m, _)| m == method) {
            Some(slot) => slot.1 = fields,
            None => self.also_load_methods.push((method.to_owned(), fields)),
        }
    }

    fn refuse_discriminator_of_file(&self) -> Result<(), Thrown> {
        if self.is_file {
            return Err(mapping_exception::discriminator_not_allowed_for_grid_fs(
                &self.name,
            ));
        }
        Ok(())
    }

    /// `setDiscriminatorField($discriminatorField)`.
    pub fn set_discriminator_field(
        &mut self,
        discriminator_field: Option<&str>,
    ) -> Result<(), Thrown> {
        self.refuse_discriminator_of_file()?;
        let Some(field) = discriminator_field else {
            self.discriminator_field = None;
            return Ok(());
        };
        if self
            .field_mappings
            .iter()
            .any(|(_, m)| util::string(m, "name").as_deref() == Some(field))
        {
            return Err(mapping_exception::discriminator_field_conflict(
                &self.name, field,
            ));
        }
        self.discriminator_field = Some(field.to_owned());
        Ok(())
    }

    /// `setDiscriminatorMap($map)`.
    pub fn set_discriminator_map(&mut self, map: &PhpArray) -> Result<(), Thrown> {
        self.refuse_discriminator_of_file()?;
        self.sub_classes.clear();
        self.discriminator_map = PhpArray::new();
        self.discriminator_value = None;
        for (value, class_name) in map.iter() {
            self.discriminator_map
                .insert(value.clone(), class_name.clone());
            let class_name = lossy(class_name)?;
            if self.name == class_name {
                self.discriminator_value = Some(value.clone());
            } else {
                if !php_reflection::class_exists(&class_name) {
                    return Err(mapping_exception::invalid_class_in_discriminator_map(
                        &class_name,
                        &self.name,
                    ));
                }
                if php_reflection::is_a(&class_name, &self.name)
                    && !class_name.eq_ignore_ascii_case(&self.name)
                {
                    self.sub_classes.push(class_name);
                }
            }
        }
        Ok(())
    }

    /// `setDiscriminatorValue($value)`.
    pub fn set_discriminator_value(&mut self, value: &str) -> Result<(), Thrown> {
        self.refuse_discriminator_of_file()?;
        self.discriminator_map
            .insert(value, Value::from(self.name.as_str()));
        self.discriminator_value = Some(Key::from(value));
        Ok(())
    }

    /// `setDefaultDiscriminatorValue($defaultDiscriminatorValue)`.
    pub fn set_default_discriminator_value(&mut self, value: Option<&str>) -> Result<(), Thrown> {
        self.refuse_discriminator_of_file()?;
        let Some(value) = value else {
            self.default_discriminator_value = None;
            return Ok(());
        };
        if !self.discriminator_map.contains_key(&Key::from(value)) {
            return Err(mapping_exception::invalid_discriminator_value(
                value, &self.name,
            ));
        }
        self.default_discriminator_value = Some(value.to_owned());
        Ok(())
    }

    /// `addIndex($keys, $options)`: `asc`/`desc` become `1`/`-1`.
    pub fn add_index(&mut self, keys: &PhpArray, options: PhpArray) {
        self.indexes
            .push(php_array! { "keys" => directions(keys), "options" => options });
    }

    /// `addSearchIndex($definition, $name, $type)`.
    pub fn add_search_index(
        &mut self,
        definition: PhpArray,
        name: Option<&str>,
        type_name: &str,
    ) -> Result<(), Thrown> {
        let name = name.unwrap_or(DEFAULT_SEARCH_INDEX_NAME);
        match type_name {
            "search" => {
                let mappings = util::array(&definition, "mappings");
                if !util::not_empty(&mappings, "dynamic") && !util::not_empty(&mappings, "fields") {
                    return Err(mapping_exception::empty_search_index_definition(
                        &self.name, name,
                    ));
                }
            }
            "vectorSearch" => {
                let is_vector = |field: &Value| {
                    matches!(field, Value::Array(field) if matches!(
                        util::string(field, "type").as_deref(),
                        Some("vector" | "autoEmbed")
                    ))
                };
                if !util::array(&definition, "fields").values().any(is_vector) {
                    return Err(mapping_exception::empty_vector_search_index_definition(
                        &self.name, name,
                    ));
                }
            }
            _ => {
                return Err(mongodb_exception::invalid_argument(format!(
                    "Search index type must be either \"search\" or \"vectorSearch\", \"{type_name}\" given."
                )));
            }
        }
        self.search_indexes.push(php_array! {
            "definition" => definition,
            "name" => name,
            "type" => type_name,
        });
        Ok(())
    }

    /// `setShardKey($keys, $options)`.
    pub fn set_shard_key(&mut self, keys: &PhpArray, options: PhpArray) -> Result<(), Thrown> {
        if self.is_inheritance_type_single_collection() && self.is_sharded() {
            return Err(
                mapping_exception::shard_key_in_single_coll_inheritance_subclass(&self.name),
            );
        }
        if self.is_embedded_document {
            return Err(mapping_exception::embedded_document_cant_have_shard_key(
                &self.name,
            ));
        }
        for key in keys.keys() {
            let field = util::key_string(key);
            let Some(mapping) = self.field_mapping(&field) else {
                continue;
            };
            if matches!(
                util::string(mapping, "type").as_deref(),
                Some(MANY | types::COLLECTION)
            ) {
                return Err(mapping_exception::no_multi_key_shard_keys(
                    &self.name, &field,
                ));
            }
            if util::string(mapping, "strategy").as_deref() != Some(STORAGE_STRATEGY_SET) {
                return Err(mapping_exception::only_set_strategy_allowed_in_shard_key(
                    &self.name, &field,
                ));
            }
        }
        self.shard_key = php_array! { "keys" => directions(keys), "options" => options };
        Ok(())
    }

    /// `setBucketName($bucketName)`: the collection is the one of its
    /// files.
    pub fn set_bucket_name(&mut self, bucket_name: &str) {
        self.bucket_name = Some(bucket_name.to_owned());
        self.collection = format!("{bucket_name}.files");
    }

    /// `markViewOf($rootClass)`.
    pub fn mark_view_of(&mut self, root_class: &str) {
        self.is_view = true;
        self.root_class = Some(root_class.to_owned());
    }

    /// `markAsTimeSeries($options)`: the time field and the metadata field
    /// must be mapped.
    pub fn mark_as_time_series(&mut self, options: TimeSeries) -> Result<(), Thrown> {
        if self.field_mapping(&options.time_field).is_none() {
            return Err(mapping_exception::time_series_field_not_found(
                &self.name,
                &options.time_field,
                "time",
            ));
        }
        if let Some(meta_field) = &options.meta_field
            && self.field_mapping(meta_field).is_none()
        {
            return Err(mapping_exception::time_series_field_not_found(
                &self.name, meta_field, "metadata",
            ));
        }
        self.time_series_options = Some(options);
        Ok(())
    }

    /// `setSubclasses($subclasses)`: adds them.
    pub fn set_subclasses(&mut self, subclasses: &[String]) {
        self.sub_classes.extend_from_slice(subclasses);
    }

    /// `mapOneEmbedded($mapping)`.
    pub fn map_one_embedded(&mut self, mapping: PhpArray) -> Result<PhpArray, Thrown> {
        self.map_association(mapping, "embedded", ONE)
    }

    /// `mapManyEmbedded($mapping)`.
    pub fn map_many_embedded(&mut self, mapping: PhpArray) -> Result<PhpArray, Thrown> {
        self.map_association(mapping, "embedded", MANY)
    }

    /// `mapOneReference($mapping)`.
    pub fn map_one_reference(&mut self, mapping: PhpArray) -> Result<PhpArray, Thrown> {
        self.map_association(mapping, "reference", ONE)
    }

    /// `mapManyReference($mapping)`.
    pub fn map_many_reference(&mut self, mapping: PhpArray) -> Result<PhpArray, Thrown> {
        self.map_association(mapping, "reference", MANY)
    }

    fn map_association(
        &mut self,
        mut mapping: PhpArray,
        kind: &str,
        type_name: &str,
    ) -> Result<PhpArray, Thrown> {
        mapping.insert(kind, Value::Bool(true));
        mapping.insert("type", Value::from(type_name));
        self.map_field(mapping)
    }

    /// `getEmbeddedFieldsMappings()`.
    pub fn get_embedded_fields_mappings(&self) -> PhpArray {
        self.association_mappings
            .iter()
            .filter(|(_, mapping)| util::not_empty(mapping, "embedded"))
            .map(|(name, mapping)| (name.as_str(), Value::Array(mapping.clone())))
            .collect()
    }

    /// `getAssociationCollectionClass($assocName)`.
    pub fn get_association_collection_class(
        &self,
        assoc_name: &str,
    ) -> Result<Option<String>, Thrown> {
        let mapping = self
            .association_mapping(assoc_name)
            .ok_or_else(|| not_an_association(assoc_name))?;
        if !util::has(mapping, "collectionClass") {
            return Err(mongodb_exception::invalid_argument(
                "collectionClass can only be applied to 'embedMany' and 'referenceMany' associations.",
            ));
        }
        Ok(util::string(mapping, "collectionClass"))
    }

    /// `hasDiscriminator()`.
    pub const fn has_discriminator(&self) -> bool {
        self.discriminator_field.is_some() && self.discriminator_value.is_some()
    }

    /// `isInheritedField($fieldName)`.
    pub fn is_inherited_field(&self, field_name: &str) -> bool {
        self.field_mapping(field_name)
            .is_some_and(|mapping| util::isset(mapping, "inherited"))
    }

    /// `setParentClasses($classNames)`: the last one is the root.
    pub fn set_parent_classes(&mut self, class_names: &[String]) {
        self.parent_classes = class_names.to_vec();
        if let Some(root) = class_names.last() {
            self.root_document_name.clone_from(root);
        }
    }

    /// `isInheritanceTypeSingleCollection()`.
    pub const fn is_inheritance_type_single_collection(&self) -> bool {
        self.inheritance_type == INHERITANCE_TYPE_SINGLE_COLLECTION
    }

    /// `isDocument()`.
    pub const fn is_document(&self) -> bool {
        !self.is_view
            && !self.is_embedded_document
            && !self.is_file
            && !self.is_query_result_document
            && !self.is_mapped_superclass
    }

    /// `isMappedToCollection()`.
    pub const fn is_mapped_to_collection(&self) -> bool {
        !self.collection.is_empty()
    }

    /// `isIdGeneratorIncrement()`.
    pub const fn is_id_generator_increment(&self) -> bool {
        self.generator_type == GENERATOR_TYPE_INCREMENT
    }

    /// `isChangeTrackingDeferredExplicit()`.
    pub const fn is_change_tracking_deferred_explicit(&self) -> bool {
        self.change_tracking_policy == CHANGETRACKING_DEFERRED_EXPLICIT
    }

    /// `isChangeTrackingNotify()`.
    pub const fn is_change_tracking_notify(&self) -> bool {
        self.change_tracking_policy == CHANGETRACKING_NOTIFY
    }

    /// `isSharded()`.
    pub fn is_sharded(&self) -> bool {
        !self.shard_key.is_empty()
    }

    /// `getBucketName()`.
    pub fn get_bucket_name(&self) -> Option<&str> {
        self.bucket_name.as_deref()
    }

    /// `getChunkSizeBytes()`.
    pub const fn get_chunk_size_bytes(&self) -> Option<i64> {
        self.chunk_size_bytes
    }

    /// `isChangeTrackingDeferredImplicit()`.
    pub const fn is_change_tracking_deferred_implicit(&self) -> bool {
        self.change_tracking_policy == CHANGETRACKING_DEFERRED_IMPLICIT
    }

    fn association(&self, field_name: &str) -> Option<i64> {
        self.field_mapping(field_name)
            .and_then(|m| util::int(m, "association"))
    }

    /// `isSingleValuedReference($fieldName)`.
    pub fn is_single_valued_reference(&self, field_name: &str) -> bool {
        self.association(field_name) == Some(REFERENCE_ONE)
    }

    /// `isCollectionValuedReference($fieldName)`.
    pub fn is_collection_valued_reference(&self, field_name: &str) -> bool {
        self.association(field_name) == Some(REFERENCE_MANY)
    }

    /// `isSingleValuedEmbed($fieldName)`.
    pub fn is_single_valued_embed(&self, field_name: &str) -> bool {
        self.association(field_name) == Some(EMBED_ONE)
    }

    /// `isCollectionValuedEmbed($fieldName)`.
    pub fn is_collection_valued_embed(&self, field_name: &str) -> bool {
        self.association(field_name) == Some(EMBED_MANY)
    }

    /// `hasReference($fieldName)`.
    pub fn has_reference(&self, field_name: &str) -> bool {
        self.field_mapping(field_name)
            .is_some_and(|m| util::isset(m, "reference"))
    }

    /// `hasEmbed($fieldName)`.
    pub fn has_embed(&self, field_name: &str) -> bool {
        self.field_mapping(field_name)
            .is_some_and(|m| util::isset(m, "embedded"))
    }

    /// `isNullable($fieldName)`.
    pub fn is_nullable(&self, field_name: &str) -> Result<bool, Thrown> {
        Ok(util::is_true(
            self.get_field_mapping(field_name)?,
            "nullable",
        ))
    }

    fn property_type(&self, name: &str) -> Option<(bool, String)> {
        let class = ReflectionClass::new(&self.name).ok()?;
        if !class.has_property(name) {
            return None;
        }
        let property = class.get_property(name).ok()?;
        Some((
            property.has_type(),
            property
                .get_type()
                .map_or_default(|t| t.get_name().to_owned()),
        ))
    }

    /// The name of a property's type, when it has one type.
    pub(crate) fn property_type_name(&self, name: &str) -> Option<String> {
        self.property_type(name)
            .filter(|(typed, name)| *typed && !name.is_empty())
            .map(|(_, name)| name)
    }

    fn validate_and_complete_typed_field_mapping(
        &self,
        mut mapping: PhpArray,
        field_name: &str,
        type_name: &str,
    ) -> Result<PhpArray, Thrown> {
        if util::isset(&mapping, "type") {
            return Ok(mapping);
        }
        let builtin = matches!(
            type_name,
            "array"
                | "bool"
                | "float"
                | "int"
                | "string"
                | "mixed"
                | "iterable"
                | "object"
                | "callable"
                | "null"
                | "false"
                | "true"
        );
        if !builtin && types::has_type(type_name) {
            mapping.insert("type", Value::from(type_name));
            return Ok(mapping);
        }
        let mut type_name = type_name.to_owned();
        if !builtin && php_reflection::enum_exists(&type_name) {
            let enum_name = php_reflection::class_info(&type_name)
                .map_or_else(|| type_name.clone(), |i| i.name().to_owned());
            let Some(backing) = enum_backing(&enum_name) else {
                return Err(mapping_exception::non_backed_enum_mapped(
                    &self.name, field_name, &enum_name,
                ));
            };
            if matches!(backing, Value::Int(_)) {
                "int"
            } else {
                "string"
            }
            .clone_into(&mut type_name);
            mapping.insert("enumType", Value::from(enum_name));
        }
        let mapped = match type_name.as_str() {
            UUID_V1 | UUID_V4 | UUID_V7 => Some(types::UUID),
            "DateTime" => Some(types::DATE),
            "DateTimeImmutable" => Some(types::DATE_IMMUTABLE),
            "array" => Some(types::HASH),
            "bool" => Some(types::BOOL),
            "float" => Some(types::FLOAT),
            "int" => Some(types::INT),
            "string" => Some(types::STRING),
            _ => None,
        };
        if let Some(mapped) = mapped {
            mapping.insert("type", Value::from(mapped));
        }
        Ok(mapping)
    }

    /// `mapField($mapping)`: completes the mapping, checks it and adds it
    /// (with its property accessor); returns the completed mapping.
    #[expect(
        clippy::too_many_lines,
        reason = "one method upstream; kept in its order"
    )]
    pub fn map_field(&mut self, mut mapping: PhpArray) -> Result<PhpArray, Thrown> {
        if !util::isset(&mapping, "fieldName") && util::isset(&mapping, "name") {
            let name = util::get(&mapping, "name");
            mapping.insert("fieldName", name);
        }
        if let Some(field_name) = util::string(&mapping, "fieldName")
            && let Some((true, type_name)) = self.property_type(&field_name)
        {
            mapping =
                self.validate_and_complete_typed_field_mapping(mapping, &field_name, &type_name)?;
            if util::string(&mapping, "type").as_deref() == Some(MANY)
                && !util::isset(&mapping, "collectionClass")
                && php_reflection::class_exists(&type_name)
            {
                mapping.insert("collectionClass", Value::from(type_name));
            }
        }
        let Some(field_name) = util::string(&mapping, "fieldName") else {
            return Err(mapping_exception::missing_field_name(&self.name));
        };
        if !util::isset(&mapping, "name") {
            mapping.insert("name", Value::from(field_name.as_str()));
        }
        let name = lossy(&util::get(&mapping, "name"))?;
        if self.identifier.as_deref() == Some(name.as_str()) && !util::not_empty(&mapping, "id") {
            return Err(mapping_exception::must_not_change_identifier_fields_type(
                &self.name, &name,
            ));
        }
        if let Some(discriminator) = &self.discriminator_field
            && *discriminator == name
        {
            return Err(mapping_exception::discriminator_field_conflict(
                &self.name,
                discriminator,
            ));
        }
        if let Some(collection_class) = util::string(&mapping, "collectionClass") {
            mapping.insert(
                "collectionClass",
                Value::from(collection_class.trim_start_matches('\\')),
            );
        }
        if util::not_empty(&mapping, "collectionClass") {
            let collection_class = util::string(&mapping, "collectionClass").unwrap_or_default();
            mongodb_exception::register_classes();
            let implements = ReflectionClass::new(&collection_class)?
                .implements_interface("Doctrine\\Common\\Collections\\Collection")?;
            if !implements {
                return Err(
                    mapping_exception::collection_class_does_not_implement_common_interface(
                        &self.name,
                        &field_name,
                        &collection_class,
                    ),
                );
            }
        }
        let embedded = util::isset(&mapping, "embedded");
        if util::isset(&mapping, "cascade") && embedded {
            return Err(mapping_exception::cascade_on_embedded_not_allowed(
                &self.name,
                &field_name,
            ));
        }
        let mut cascades: Vec<String> = match util::get(&mapping, "cascade") {
            Value::Null => Vec::new(),
            Value::Array(list) => list
                .values()
                .map(|v| lossy(v).map(|s| s.to_lowercase()))
                .collect::<Result<_, _>>()?,
            other => vec![lossy(&other)?.to_lowercase()],
        };
        if cascades.iter().any(|c| c == "all") || embedded {
            cascades = ["remove", "persist", "refresh", "merge", "detach"]
                .map(str::to_owned)
                .to_vec();
        }
        if embedded {
            mapping.remove(&Key::from("cascade"));
        } else if util::isset(&mapping, "cascade") {
            mapping.insert(
                "cascade",
                Value::Array(PhpArray::list(
                    cascades.iter().map(|c| Value::from(c.as_str())),
                )),
            );
        }
        for (key, cascade) in [
            ("isCascadeRemove", "remove"),
            ("isCascadePersist", "persist"),
            ("isCascadeRefresh", "refresh"),
            ("isCascadeMerge", "merge"),
            ("isCascadeDetach", "detach"),
        ] {
            mapping.insert(key, Value::Bool(cascades.iter().any(|c| c == cascade)));
        }

        if util::is_true(&mapping, "id") {
            mapping.insert("name", Value::from("_id"));
            self.identifier = Some(field_name.clone());
            if let Some(strategy) = util::string(&mapping, "strategy") {
                self.generator_type = match strategy.to_uppercase().as_str() {
                    "AUTO" => GENERATOR_TYPE_AUTO,
                    "INCREMENT" => GENERATOR_TYPE_INCREMENT,
                    "UUID" => GENERATOR_TYPE_UUID,
                    "ALNUM" => GENERATOR_TYPE_ALNUM,
                    "CUSTOM" => GENERATOR_TYPE_CUSTOM,
                    "NONE" => GENERATOR_TYPE_NONE,
                    other => {
                        return Err(Thrown::new(
                            "Error",
                            format!(
                                "Undefined constant {}::GENERATOR_TYPE_{other}",
                                ClassMetadata::CLASS
                            ),
                            0,
                        ));
                    }
                };
            }
            self.generator_options = util::array(&mapping, "options");
            if self.generator_type != GENERATOR_TYPE_AUTO {
                if util::not_empty(&self.generator_options, "type") {
                    let type_name = util::to_string(&util::get(&self.generator_options, "type"))?;
                    mapping.insert("type", Value::String(type_name));
                } else if !util::not_empty(&mapping, "type") {
                    let type_name = if self.generator_type == GENERATOR_TYPE_INCREMENT {
                        types::INT
                    } else {
                        types::CUSTOMID
                    };
                    mapping.insert("type", Value::from(type_name));
                }
            } else if util::string(&mapping, "type").as_deref() != Some(types::UUID) {
                mapping.insert("type", Value::from(types::ID));
            }
            self.generator_options.remove(&Key::from("type"));
        } else if !util::isset(&mapping, "type") {
            mapping.insert("type", Value::from(types::STRING));
        }
        if !util::isset(&mapping, "nullable") {
            mapping.insert("nullable", Value::Bool(false));
        }

        let mut encrypt = util::array(&mapping, "encrypt");
        if util::isset(&encrypt, "queryType") {
            // The encrypted range query options min and max must be
            // converted to the database type
            let field_type = types::get_type(&lossy(&util::get(&mapping, "type"))?)?;
            for option in ["min", "max"] {
                if util::isset(&encrypt, option) {
                    let value =
                        field_type.convert_to_database_value(&util::get(&encrypt, option))?;
                    encrypt.insert(option, value);
                }
            }
            mapping.insert("encrypt", Value::Array(encrypt));
        }

        let reference = util::isset(&mapping, "reference");
        if reference
            && util::string(&mapping, "storeAs").as_deref() == Some(REFERENCE_STORE_AS_ID)
            && !util::isset(&mapping, "targetDocument")
        {
            return Err(
                mapping_exception::simple_reference_requires_target_document(
                    &self.name,
                    &field_name,
                ),
            );
        }
        if reference
            && !util::not_empty(&mapping, "targetDocument")
            && !util::not_empty(&mapping, "discriminatorMap")
            && (util::isset(&mapping, "mappedBy") || util::isset(&mapping, "inversedBy"))
        {
            return Err(
                mapping_exception::owning_and_inverse_references_require_target_document(
                    &self.name,
                    &field_name,
                ),
            );
        }
        if util::isset(&mapping, "targetDocument") && util::isset(&mapping, "discriminatorMap") {
            deprecation::trigger(
                "2.2",
                &format!(
                    "Mapping both \"targetDocument\" and \"discriminatorMap\" on field \"{field_name}\" in class \"{}\" is deprecated. Only one of them can be used at a time",
                    self.name
                ),
            )?;
        }
        let type_name = lossy(&util::get(&mapping, "type"))?;
        if self.is_embedded_document
            && type_name == MANY
            && let Some(strategy) = util::string(&mapping, "strategy")
            && is_atomic(&strategy)
        {
            return Err(mapping_exception::atomic_collection_strategy_not_allowed(
                &strategy,
                &self.name,
                &field_name,
            ));
        }
        if util::isset(&mapping, "repositoryMethod")
            && (util::not_empty(&mapping, "skip")
                || util::not_empty(&mapping, "limit")
                || util::not_empty(&mapping, "sort"))
        {
            return Err(
                mapping_exception::repository_method_can_not_be_combined_with_skip_limit_and_sort(
                    &self.name,
                    &field_name,
                ),
            );
        }
        let association = match (reference, embedded, type_name.as_str()) {
            (true, _, ONE) => Some(REFERENCE_ONE),
            (true, _, MANY) => Some(REFERENCE_MANY),
            (_, true, ONE) => Some(EMBED_ONE),
            (_, true, MANY) => Some(EMBED_MANY),
            _ => None,
        };
        if let Some(association) = association {
            mapping.insert("association", Value::Int(association));
            if !util::isset(&mapping, "targetDocument")
                && !util::isset(&mapping, "discriminatorField")
            {
                mapping.insert(
                    "discriminatorField",
                    Value::from(DEFAULT_DISCRIMINATOR_FIELD),
                );
            }
        }
        if let Some(target) = util::string(&mapping, "targetDocument")
            && !php_reflection::class_exists(&target)
            && !php_reflection::interface_exists(&target)
        {
            return Err(mapping_exception::invalid_target_document(
                &target,
                &self.name,
                &field_name,
            ));
        }
        if let Value::Array(map) = util::get(&mapping, "discriminatorMap") {
            for class in map.values() {
                let class = lossy(class)?;
                if !php_reflection::class_exists(&class)
                    && !php_reflection::interface_exists(&class)
                {
                    return Err(
                        mapping_exception::invalid_class_in_reference_discriminator_map(
                            &class,
                            &self.name,
                            &field_name,
                        ),
                    );
                }
            }
        }
        if util::isset(&mapping, "version") {
            mapping.insert("notSaved", Value::Bool(true));
            self.set_version_mapping(&mapping)?;
        }
        if util::isset(&mapping, "lock") {
            mapping.insert("notSaved", Value::Bool(true));
            self.set_lock_mapping(&mapping)?;
        }
        let mut owning = true;
        if reference {
            if util::not_empty(&mapping, "mappedBy") || util::isset(&mapping, "repositoryMethod") {
                owning = false;
            }
            if !util::isset(&mapping, "orphanRemoval") {
                mapping.insert("orphanRemoval", Value::Bool(false));
            }
        }
        mapping.insert("isOwningSide", Value::Bool(owning));
        mapping.insert("isInverseSide", Value::Bool(!owning));
        if util::not_empty(&mapping, "prime") && (association != Some(REFERENCE_MANY) || owning) {
            return Err(
                mapping_exception::reference_primers_only_supported_for_inverse_reference_many(
                    &self.name,
                    &field_name,
                ),
            );
        }

        if self.is_file {
            let name = lossy(&util::get(&mapping, "name"))?;
            if !ALLOWED_GRIDFS_FIELDS.contains(&name.as_str()) {
                return Err(mapping_exception::field_not_allowed_for_grid_fs(
                    &self.name,
                    &field_name,
                ));
            }
        }

        self.apply_storage_strategy(&mut mapping, &field_name, &type_name)?;
        self.check_duplicate_mapping(&mapping, &field_name, &name)?;

        let replacement = match type_name.as_str() {
            types::BOOLEAN => Some(types::BOOL),
            types::INTEGER | types::INTID => Some(types::INT),
            _ => None,
        };
        if let Some(replacement) = replacement {
            deprecation::trigger(
                "2.1",
                &format!(
                    "The \"{type_name}\" mapping type is deprecated. Use \"{replacement}\" instead."
                ),
            )?;
        }

        put(&mut self.field_mappings, &field_name, mapping.clone());
        if association.is_some() {
            put(&mut self.association_mappings, &field_name, mapping.clone());
        }

        let mut accessor = property_accessors::create_property_accessor(&self.name, &field_name)?;
        if let Some(enum_type) = util::string(&mapping, "enumType") {
            if !php_reflection::enum_exists(&enum_type) {
                return Err(mapping_exception::non_enum_type_mapped(
                    &self.name,
                    &field_name,
                    &enum_type,
                ));
            }
            if enum_backing(&enum_type).is_none() {
                return Err(mapping_exception::non_backed_enum_mapped(
                    &self.name,
                    &field_name,
                    &enum_type,
                ));
            }
            accessor = property_accessors::enum_property_accessor(accessor, &enum_type);
        }
        self.property_accessors.insert(field_name, accessor);
        Ok(mapping)
    }

    fn apply_storage_strategy(
        &self,
        mapping: &mut PhpArray,
        field_name: &str,
        type_name: &str,
    ) -> Result<(), Thrown> {
        if util::isset(mapping, "id") {
            return Ok(());
        }
        let (default, allowed): (&str, Vec<&str>) = match type_name {
            MANY => (
                STORAGE_STRATEGY_PUSH_ALL,
                vec![
                    STORAGE_STRATEGY_PUSH_ALL,
                    STORAGE_STRATEGY_ADD_TO_SET,
                    STORAGE_STRATEGY_SET,
                    STORAGE_STRATEGY_SET_ARRAY,
                    STORAGE_STRATEGY_ATOMIC_SET,
                    STORAGE_STRATEGY_ATOMIC_SET_ARRAY,
                ],
            ),
            ONE => (STORAGE_STRATEGY_SET, vec![STORAGE_STRATEGY_SET]),
            _ => {
                let mut allowed = vec![STORAGE_STRATEGY_SET];
                if types::get_type(type_name)?.is_incrementable() {
                    allowed.push(STORAGE_STRATEGY_INCREMENT);
                }
                (STORAGE_STRATEGY_SET, allowed)
            }
        };
        if !util::isset(mapping, "strategy") {
            mapping.insert("strategy", Value::from(default));
        }
        let strategy = lossy(&util::get(mapping, "strategy"))?;
        if !allowed.contains(&strategy.as_str()) {
            return Err(mapping_exception::invalid_storage_strategy(
                &self.name, field_name, type_name, &strategy,
            ));
        }
        if util::isset(mapping, "reference")
            && type_name == MANY
            && util::is_true(mapping, "isOwningSide")
            && util::not_empty(mapping, "sort")
            && !uses_set(&strategy)
        {
            return Err(
                mapping_exception::reference_many_sort_must_not_be_used_with_non_set_collection_strategy(
                    &self.name, field_name, &strategy,
                ),
            );
        }
        Ok(())
    }

    fn check_duplicate_mapping(
        &self,
        mapping: &PhpArray,
        field_name: &str,
        name: &str,
    ) -> Result<(), Thrown> {
        if util::get(mapping, "notSaved").is_truthy() {
            return Ok(());
        }
        for (other_field, other) in &self.field_mappings {
            if other_field == field_name
                || util::string(other, "name").as_deref() != Some(name)
                || util::get(other, "notSaved").is_truthy()
            {
                continue;
            }
            return Err(mapping_exception::duplicate_database_field_name(
                &self.name,
                field_name,
                name,
                other_field,
            ));
        }
        Ok(())
    }

    /// `setVersionMapping($mapping)`.
    pub fn set_version_mapping(&mut self, mapping: &PhpArray) -> Result<(), Thrown> {
        let type_name = util::string(mapping, "type").unwrap_or_default();
        if !types::get_type(&type_name)?.is_versionable() {
            return Err(mongodb_exception::invalid_version_field_type(&type_name));
        }
        self.is_versioned = true;
        self.version_field = util::string(mapping, "fieldName");
        Ok(())
    }

    /// `setLockMapping($mapping)`.
    pub fn set_lock_mapping(&mut self, mapping: &PhpArray) -> Result<(), Thrown> {
        let type_name = util::string(mapping, "type").unwrap_or_default();
        if type_name != types::INT {
            return Err(mongodb_exception::invalid_lock_field_type(&type_name));
        }
        self.is_lockable = true;
        self.lock_field = util::string(mapping, "fieldName");
        Ok(())
    }

    /// `addInheritedFieldMapping($fieldMapping)`.
    pub fn add_inherited_field_mapping(&mut self, field_mapping: PhpArray) {
        let field_name = util::string(&field_mapping, "fieldName").unwrap_or_default();
        if util::isset(&field_mapping, "association") {
            put(
                &mut self.association_mappings,
                &field_name,
                field_mapping.clone(),
            );
        }
        put(&mut self.field_mappings, &field_name, field_mapping);
    }

    /// `addInheritedAssociationMapping($mapping)`.
    pub fn add_inherited_association_mapping(&mut self, mapping: PhpArray) {
        let field_name = util::string(&mapping, "fieldName").unwrap_or_default();
        put(&mut self.association_mappings, &field_name, mapping);
    }

    fn accessor(&self, field: &str) -> Result<Accessor, Thrown> {
        self.property_accessors
            .get(field)
            .cloned()
            .ok_or_else(|| mapping_exception::mapping_not_found(&self.name, field))
    }

    fn id_type(&self) -> Result<String, Thrown> {
        let mapping = self.get_identifier_mapping()?;
        Ok(util::string(mapping, "type").unwrap_or_default())
    }
}

/// A class's metadata.
#[derive(Debug)]
pub struct ClassMetadata {
    name: String,
    info: RwLock<ClassMetadataInfo>,
}

impl ClassMetadata {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";

    /// `new ClassMetadata($documentName)`.
    pub fn new(document_name: &str) -> Result<Self, Thrown> {
        let info = ClassMetadataInfo::new(document_name)?;
        Ok(Self {
            name: info.name.clone(),
            info: RwLock::new(info),
        })
    }

    /// The state, to read.
    pub fn read(&self) -> RwLockReadGuard<'_, ClassMetadataInfo> {
        self.info.read().ignore_poison()
    }

    /// The state, to change.
    pub fn write(&self) -> RwLockWriteGuard<'_, ClassMetadataInfo> {
        self.info.write().ignore_poison()
    }

    /// `$name`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `$identifier`.
    pub fn identifier(&self) -> Option<String> {
        self.read().identifier.clone()
    }

    /// `$isEmbeddedDocument`.
    pub fn is_embedded_document(&self) -> bool {
        self.read().is_embedded_document
    }

    /// `$isMappedSuperclass`.
    pub fn is_mapped_superclass(&self) -> bool {
        self.read().is_mapped_superclass
    }

    /// `$isReadOnly`.
    pub fn is_read_only(&self) -> bool {
        self.read().is_read_only
    }

    /// `getCollection()`.
    pub fn get_collection(&self) -> String {
        self.read().collection.clone()
    }

    /// `getDatabase()`.
    pub fn get_database(&self) -> Option<String> {
        self.read().db.clone()
    }

    /// `getFieldMapping($fieldName)`.
    pub fn get_field_mapping(&self, field_name: &str) -> Result<PhpArray, Thrown> {
        self.read().get_field_mapping(field_name).cloned()
    }

    /// `$fieldMappings`, in order.
    pub fn field_mappings(&self) -> Vec<(String, PhpArray)> {
        self.read().field_mappings.clone()
    }

    /// `$associationMappings`, in order.
    pub fn association_mappings(&self) -> Vec<(String, PhpArray)> {
        self.read().association_mappings.clone()
    }

    /// `$fieldMappings` as a PHP array.
    pub fn get_field_mappings(&self) -> PhpArray {
        let mut array = PhpArray::new();
        for (name, mapping) in &self.read().field_mappings {
            array.insert(name.as_str(), Value::Array(mapping.clone()));
        }
        array
    }

    /// `getIdentifierValue($document)`.
    pub fn get_identifier_value(&self, document: &Object) -> Result<Value, Thrown> {
        let accessor = {
            let info = self.read();
            info.accessor(info.identifier.as_deref().unwrap_or_default())?
        };
        accessor.get_value(&**document)
    }

    /// `getIdentifierObject($document)`.
    pub fn get_identifier_object(&self, document: &Object) -> Result<Value, Thrown> {
        let id = self.get_identifier_value(document)?;
        self.get_database_identifier_value(&id)
    }

    /// `setIdentifierValue($document, $id)`.
    pub fn set_identifier_value(&self, document: &Object, id: &Value) -> Result<(), Thrown> {
        let id = self.get_php_identifier_value(id)?;
        let accessor = {
            let info = self.read();
            info.accessor(info.identifier.as_deref().unwrap_or_default())?
        };
        accessor.set_value(&**document, id)
    }

    /// `getFieldValue($document, $field)`: initializes a lazy document,
    /// unless the field is the identifier.
    pub fn get_field_value(&self, document: &Object, field: &str) -> Result<Value, Thrown> {
        if self.read().identifier.as_deref() != Some(field)
            && let Some(object) = DocumentObject::of(&**document)
        {
            object.initialize()?;
        }
        self.accessor_value(document, field)
    }

    /// `$class->propertyAccessors[$field]->getValue($document)`: a lazy
    /// document stays as it is.
    pub(crate) fn accessor_value(&self, document: &Object, field: &str) -> Result<Value, Thrown> {
        let accessor = self.read().accessor(field)?;
        accessor.get_value(&**document)
    }

    /// `setFieldValue($document, $field, $value)`: initializes a lazy
    /// document first.
    pub fn set_field_value(
        &self,
        document: &Object,
        field: &str,
        value: Value,
    ) -> Result<(), Thrown> {
        if let Some(object) = DocumentObject::of(&**document) {
            object.initialize()?;
        }
        self.set_accessor_value(document, field, value)
    }

    /// `$class->propertyAccessors[$field]->setValue($document, $value)`.
    pub(crate) fn set_accessor_value(
        &self,
        document: &Object,
        field: &str,
        value: Value,
    ) -> Result<(), Thrown> {
        let accessor = self.read().accessor(field)?;
        accessor.set_value(&**document, value)
    }

    /// `getPHPIdentifierValue($id)`.
    pub fn get_php_identifier_value(&self, id: &Value) -> Result<Value, Thrown> {
        let id_type = self.read().id_type()?;
        types::get_type(&id_type)?.convert_to_php_value(id)
    }

    /// `getDatabaseIdentifierValue($id)`.
    pub fn get_database_identifier_value(&self, id: &Value) -> Result<Value, Thrown> {
        let id_type = self.read().id_type()?;
        types::get_type(&id_type)?.convert_to_database_value(id)
    }

    /// `$reflFields` and `getReflectionProperties()`: the deprecated
    /// reflection properties.
    pub const fn get_reflection_properties(&self) -> LegacyReflectionFields<'_> {
        LegacyReflectionFields::new(self)
    }

    /// `getReflectionProperty($name)`.
    ///
    /// # Errors
    ///
    /// `OutOfBoundsException` for a field that the class does not have.
    pub fn get_reflection_property(&self, name: &str) -> Result<Accessor, Thrown> {
        self.get_reflection_properties().offset_get(name)
    }

    /// `newInstance()`: an instance made without calling the constructor.
    pub fn new_instance(&self) -> Result<Object, Thrown> {
        ReflectionClass::new(&self.name)?.new_instance_without_constructor()
    }

    /// `hasLifecycleCallbacks($event)`.
    pub fn has_lifecycle_callbacks(&self, event: &str) -> bool {
        self.read().has_lifecycle_callbacks(event)
    }

    /// `invokeLifecycleCallbacks($event, $document, $arguments)`: calls
    /// each callback method with the event arguments (or none).
    pub fn invoke_lifecycle_callbacks(
        &self,
        event: &str,
        document: &Object,
        arguments: Option<&dyn EventArgs>,
    ) -> Result<(), Thrown> {
        let (is_view, callbacks) = {
            let info = self.read();
            (info.is_view, info.get_lifecycle_callbacks(event))
        };
        if is_view {
            return Ok(());
        }
        if !document.instance_of(&self.name) {
            return Err(mongodb_exception::invalid_argument(format!(
                "Expected document class \"{}\"; found: \"{}\"",
                self.name,
                document.class()
            )));
        }
        for callback in callbacks {
            object::invoke(
                document,
                &callback,
                Call {
                    arguments: &[],
                    event: arguments,
                },
            )?;
        }
        Ok(())
    }
}

impl PersistenceClassMetadata for ClassMetadata {
    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_identifier(&self) -> Vec<String> {
        vec![self.identifier().unwrap_or_default()]
    }

    fn get_reflection_class(&self) -> Result<ReflectionClass, Thrown> {
        ReflectionClass::new(&self.name)
    }

    fn is_identifier(&self, field_name: &str) -> bool {
        self.read().identifier.as_deref() == Some(field_name)
    }

    fn has_field(&self, field_name: &str) -> bool {
        self.read().field_mapping(field_name).is_some()
    }

    fn has_association(&self, field_name: &str) -> bool {
        let info = self.read();
        info.has_reference(field_name) || info.has_embed(field_name)
    }

    fn is_single_valued_association(&self, field_name: &str) -> bool {
        let info = self.read();
        info.is_single_valued_reference(field_name) || info.is_single_valued_embed(field_name)
    }

    fn is_collection_valued_association(&self, field_name: &str) -> bool {
        let info = self.read();
        info.is_collection_valued_reference(field_name)
            || info.is_collection_valued_embed(field_name)
    }

    fn get_field_names(&self) -> Vec<String> {
        self.read()
            .field_mappings
            .iter()
            .map(|(n, _)| n.clone())
            .collect()
    }

    fn get_identifier_field_names(&self) -> Vec<String> {
        self.get_identifier()
    }

    fn get_association_names(&self) -> Vec<String> {
        self.read()
            .association_mappings
            .iter()
            .map(|(n, _)| n.clone())
            .collect()
    }

    fn get_type_of_field(&self, field_name: &str) -> Result<Option<String>, Thrown> {
        Ok(self
            .read()
            .field_mapping(field_name)
            .and_then(|m| util::string(m, "type")))
    }

    fn get_association_target_class(&self, assoc_name: &str) -> Result<Option<String>, Thrown> {
        let target = self
            .read()
            .association_mapping(assoc_name)
            .map(|mapping| util::string(mapping, "targetDocument"));
        target.ok_or_else(|| not_an_association(assoc_name))
    }

    fn is_association_inverse_side(&self, _assoc_name: &str) -> bool {
        false
    }

    fn get_association_mapped_by_target_field(&self, _assoc_name: &str) -> Result<String, Thrown> {
        Err(Thrown::new(
            "BadMethodCallException",
            format!(
                "{}::getAssociationMappedByTargetField() is not implemented yet.",
                Self::CLASS
            ),
            0,
        ))
    }

    fn get_identifier_values(&self, object: &Object) -> Result<PhpArray, Thrown> {
        let mut values = PhpArray::new();
        values.insert(
            self.identifier().unwrap_or_default(),
            self.get_identifier_value(object)?,
        );
        Ok(values)
    }
}

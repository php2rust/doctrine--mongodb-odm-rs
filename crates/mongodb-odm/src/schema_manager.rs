//! `Doctrine\ODM\MongoDB\SchemaManager`: creates and drops the collections,
//! indexes and databases of the mapped documents.
//!
//! The search indexes, the validators and the sharding are in modules of
//! their own.
//!
//! Upstream: doctrine/mongodb-odm src/SchemaManager.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::collections::HashSet;
use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, compare, php_array};
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory;
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::model::IndexInfo;

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::{
    ClassMetadata, INHERITANCE_TYPE_SINGLE_COLLECTION, TimeSeries,
};
use crate::mapping::class_metadata_properties::granularity_case;
use crate::utility::EncryptedFieldsMapGenerator;
use crate::{hydrator, mongodb_exception, util};

mod search_indexes;
mod sharding;
mod validators;

/// `SchemaManager::ALLOWED_MISSING_INDEX_OPTIONS`.
const ALLOWED_MISSING_INDEX_OPTIONS: [&str; 10] = [
    "background",
    "partialFilterExpression",
    "sparse",
    "unique",
    "weights",
    "default_language",
    "language_override",
    "textIndexVersion",
    "name",
    "2dsphereIndexVersion",
];

/// `SchemaManager`.
#[derive(Debug, Clone)]
pub struct SchemaManager {
    dm: Weak<DocumentManager>,
}

/// `getWriteOptions($maxTimeMs, $writeConcern, $options)`.
fn write_options(
    max_time_ms: Option<i64>,
    write_concern: Option<&Value>,
    mut options: PhpArray,
) -> PhpArray {
    options.remove(&Key::from("maxTimeMs"));
    options.remove(&Key::from("writeConcern"));
    if let Some(max_time_ms) = max_time_ms {
        options.insert("maxTimeMs", Value::Int(max_time_ms));
    }
    if let Some(write_concern) = write_concern {
        options.insert("writeConcern", write_concern.clone());
    }
    options
}

fn is_text(index_type: &Value) -> bool {
    index_type.identical(&Value::from("text"))
}

/// `isEquivalentIndexKeys($mongoIndex, $documentIndex)`.
///
/// The text fields of a document index are left out when the MongoDB index
/// is a text index, as are its internal `_fts`/`_ftsx` keys:
/// [`is_equivalent_text_index_weights`] compares them. The numeric types may
/// differ; the order of the keys may not.
fn is_equivalent_index_keys(mongo_index: &IndexInfo, document_index: &PhpArray) -> bool {
    let mut mongo_keys = mongo_index.key();
    let mut document_keys = util::array(document_index, "keys");
    if !has_text_indexes_at_same_position(&mongo_keys, &document_keys) {
        return false;
    }
    if mongo_keys.get(&Key::from("_fts")).is_some_and(is_text) {
        mongo_keys.remove(&Key::from("_fts"));
        mongo_keys.remove(&Key::from("_ftsx"));
        let text_fields: Vec<Key> = document_keys
            .iter()
            .filter(|(_, index_type)| is_text(index_type))
            .map(|(key, _)| key.clone())
            .collect();
        for key in text_fields {
            document_keys.remove(&key);
        }
    }
    mongo_keys.keys().eq(document_keys.keys())
        && compare::loose_equals(&Value::Array(mongo_keys), &Value::Array(document_keys))
}

/// `hasTextIndexesAtSamePosition($mongoIndex, $documentIndex)`.
fn has_text_indexes_at_same_position(mongo_keys: &PhpArray, document_keys: &PhpArray) -> bool {
    let fts = Key::from("_fts");
    let ftsx = Key::from("_ftsx");
    let mongo_position = mongo_keys
        .keys()
        .filter(|key| **key != ftsx)
        .position(|key| *key == fts);
    let document_position = document_keys.values().position(is_text);
    mongo_position == document_position
}

/// `isEquivalentIndexOptions($mongoIndex, $documentIndex)`.
///
/// Indexes differ when their `sparse` or `unique` options, their geospatial
/// options (`bits`, `max`, `min`), their `partialFilterExpression` or their
/// text options differ, or when only one of them has another option.
fn is_equivalent_index_options(mongo_index: &IndexInfo, document_index: &PhpArray) -> bool {
    let mut mongo_options = mongo_index.debug_info();
    for key in ["v", "ns", "key"] {
        mongo_options.remove(&Key::from(key));
    }
    let document_options = util::array(document_index, "options");
    if index_options_are_missing(&mongo_options, &document_options) {
        return false;
    }
    if ["sparse", "unique", "partialFilterExpression"]
        .iter()
        .any(|option| {
            util::not_empty(&mongo_options, option) != util::not_empty(&document_options, option)
        })
    {
        return false;
    }
    if util::isset(&mongo_options, "weights")
        && !is_equivalent_text_index_weights(&mongo_options, document_index, &document_options)
    {
        return false;
    }
    // Text indexes always report defaults for the last three: they are
    // compared only when the document index has explicit values.
    [
        "bits",
        "max",
        "min",
        "partialFilterExpression",
        "default_language",
        "language_override",
        "textIndexVersion",
    ]
    .iter()
    .all(|option| {
        !util::isset(&mongo_options, option)
            || !util::isset(&document_options, option)
            || util::get(&mongo_options, option).identical(&util::get(&document_options, option))
    })
}

/// `indexOptionsAreMissing($mongoIndexOptions, $documentIndexOptions)`: one
/// index has an option the other lacks, other than the
/// `ALLOWED_MISSING_INDEX_OPTIONS`.
fn index_options_are_missing(mongo_options: &PhpArray, document_options: &PhpArray) -> bool {
    let missing = |from: &PhpArray, other: &PhpArray| {
        from.keys().any(|key| {
            !ALLOWED_MISSING_INDEX_OPTIONS.contains(&util::key_string(key).as_str())
                && !other.contains_key(key)
        })
    };
    missing(mongo_options, document_options) || missing(document_options, mongo_options)
}

/// `isEquivalentTextIndexWeights($mongoIndex, $documentIndex)`: text fields
/// without a weight weigh 1. The order and the numeric types may differ.
fn is_equivalent_text_index_weights(
    mongo_options: &PhpArray,
    document_index: &PhpArray,
    document_options: &PhpArray,
) -> bool {
    let mut document_weights = util::array(document_options, "weights");
    for (key, index_type) in util::array(document_index, "keys").iter() {
        if is_text(index_type) && !util::isset_key(&document_weights, key) {
            document_weights.insert(key.clone(), Value::Int(1));
        }
    }
    compare::loose_equals(
        &Value::Array(util::array(mongo_options, "weights")),
        &Value::Array(document_weights),
    )
}

fn skipped(class: &ClassMetadata, with_view: bool) -> bool {
    let info = class.read();
    info.is_mapped_superclass
        || info.is_embedded_document
        || info.is_query_result_document
        || (with_view && info.is_view)
}

/// The options of a time series collection; the `null` ones are left out.
fn time_series_options(options: &TimeSeries) -> PhpArray {
    let mut result = php_array! { "timeField" => options.time_field.as_str() };
    if let Some(meta_field) = &options.meta_field {
        result.insert("metaField", meta_field.as_str().into());
    }
    if let Some(granularity) = &options.granularity {
        result.insert("granularity", granularity_case(granularity));
    }
    if let Some(seconds) = options.bucket_max_span_seconds {
        result.insert("bucketMaxSpanSeconds", Value::Int(seconds));
    }
    if let Some(seconds) = options.bucket_rounding_seconds {
        result.insert("bucketRoundingSeconds", Value::Int(seconds));
    }
    result
}

/// `getDocumentBucket($class)->getChunksCollection()`.
fn chunks_collection(dm: &DocumentManager, class_name: &str) -> Result<Collection, Thrown> {
    let bucket = dm.get_document_bucket(class_name)?;
    dm.get_document_database(class_name)?.get_collection(
        &format!("{}.chunks", bucket.bucket_name()),
        &PhpArray::new(),
    )
}

/// `ensureGridFSIndexes($class, $maxTimeMs, $writeConcern, $background)`.
fn ensure_grid_fs_indexes(
    dm: &DocumentManager,
    class: &ClassMetadata,
    max_time_ms: Option<i64>,
    write_concern: Option<&Value>,
    background: bool,
) -> Result<(), Thrown> {
    let is = |index: &IndexInfo, keys: &PhpArray| {
        Value::Array(index.key()).identical(&Value::Array(keys.clone()))
    };
    let chunks = chunks_collection(dm, class.name())?;
    // GRIDFS_FILE_COLLECTION_INDEX
    let keys = php_array! { "files_id" => 1, "n" => 1 };
    if !chunks
        .list_indexes(&PhpArray::new())?
        .iter()
        .any(|index| index.is_unique() && is(index, &keys))
    {
        let options = php_array! { "unique" => true, "background" => background };
        chunks.create_index(
            &keys.into(),
            &write_options(max_time_ms, write_concern, options),
        )?;
    }
    let files = dm.get_document_collection(class.name())?;
    // GRIDFS_CHUNKS_COLLECTION_INDEX
    let keys = php_array! { "filename" => 1, "uploadDate" => 1 };
    if !files
        .list_indexes(&PhpArray::new())?
        .iter()
        .any(|index| is(index, &keys))
    {
        let options = php_array! { "background" => background };
        files.create_index(
            &keys.into(),
            &write_options(max_time_ms, write_concern, options),
        )?;
    }
    Ok(())
}

impl SchemaManager {
    /// `new SchemaManager($dm, $metadataFactory)`.
    pub const fn new(dm: Weak<DocumentManager>) -> Self {
        Self { dm }
    }

    fn dm(&self) -> Result<Arc<DocumentManager>, Thrown> {
        self.dm
            .upgrade()
            .ok_or_else(mongodb_exception::document_manager_closed)
    }

    fn all_metadata(&self) -> Result<Vec<Arc<ClassMetadata>>, Thrown> {
        self.dm()?.get_metadata_factory().get_all_metadata()
    }

    /// `ensureIndexes($maxTimeMs, $writeConcern, $background)`.
    pub fn ensure_indexes(
        &self,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
        background: bool,
    ) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            if skipped(&class, true) {
                continue;
            }
            self.ensure_document_indexes(class.name(), max_time_ms, write_concern, background)?;
        }
        Ok(())
    }

    /// `updateIndexes($maxTimeMs, $writeConcern)`.
    pub fn update_indexes(
        &self,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            if skipped(&class, true) {
                continue;
            }
            self.update_document_indexes(class.name(), max_time_ms, write_concern)?;
        }
        Ok(())
    }

    /// `updateDocumentIndexes($documentName, $maxTimeMs, $writeConcern)`.
    pub fn update_document_indexes(
        &self,
        document_name: &str,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, true) {
            return Err(mongodb_exception::invalid_argument(
                "Cannot update document indexes for mapped super classes, embedded documents or aggregation result documents.",
            ));
        }
        let document_indexes = self.get_document_indexes(document_name)?;
        let collection = dm.get_document_collection(document_name)?;
        for mongo_index in collection.list_indexes(&PhpArray::new())? {
            if mongo_index.name() == "_id_" {
                continue;
            }
            if document_indexes
                .iter()
                .any(|index| Self::is_mongo_index_equivalent_to_document_index(&mongo_index, index))
            {
                continue;
            }
            collection.drop_index(
                &mongo_index.name(),
                &write_options(max_time_ms, write_concern, PhpArray::new()),
            )?;
        }
        self.ensure_document_indexes(document_name, max_time_ms, write_concern, false)
    }

    /// `isMongoIndexEquivalentToDocumentIndex($mongoIndex, $documentIndex)`:
    /// the same keys in the same order, and equivalent options.
    pub fn is_mongo_index_equivalent_to_document_index(
        mongo_index: &IndexInfo,
        document_index: &PhpArray,
    ) -> bool {
        is_equivalent_index_keys(mongo_index, document_index)
            && is_equivalent_index_options(mongo_index, document_index)
    }

    /// `getDocumentIndexes($documentName)`.
    pub fn get_document_indexes(&self, document_name: &str) -> Result<Vec<PhpArray>, Thrown> {
        let mut visited = HashSet::new();
        self.do_get_document_indexes(document_name, &mut visited)
    }

    fn do_get_document_indexes(
        &self,
        document_name: &str,
        visited: &mut HashSet<String>,
    ) -> Result<Vec<PhpArray>, Thrown> {
        if !visited.insert(document_name.to_owned()) {
            return Ok(Vec::new());
        }
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        let mut indexes = self.prepare_indexes(&class)?;
        let mut embedded_cache: Vec<(String, Vec<PhpArray>)> = Vec::new();
        for (_, mapping) in class.field_mappings() {
            let name = util::string(&mapping, "name").unwrap_or_default();
            if util::isset(&mapping, "embedded") {
                let possible: Vec<String> =
                    if let Some(target) = util::string(&mapping, "targetDocument") {
                        vec![target]
                    } else if util::isset(&mapping, "discriminatorMap") {
                        let mut seen = Vec::new();
                        for value in util::array(&mapping, "discriminatorMap").values() {
                            let class_name = util::to_string(value)?.to_string_lossy().into_owned();
                            if !seen.contains(&class_name) {
                                seen.push(class_name);
                            }
                        }
                        seen
                    } else {
                        continue;
                    };
                for embed in possible {
                    let embedded_indexes = if let Some((_, cached)) =
                        embedded_cache.iter().find(|(c, _)| *c == embed)
                    {
                        cached.clone()
                    } else {
                        let found = self.do_get_document_indexes(&embed, visited)?;
                        embedded_cache.push((embed.clone(), found.clone()));
                        found
                    };
                    for mut index in embedded_indexes {
                        let mut keys = PhpArray::new();
                        for (key, value) in util::array(&index, "keys").iter() {
                            keys.insert(
                                format!("{name}.{}", util::key_string(key)).as_str(),
                                value.clone(),
                            );
                        }
                        index.insert("keys", Value::Array(keys));
                        let mut options = util::array(&index, "options");
                        if let Some(index_name) = util::string(&options, "name") {
                            options.insert(
                                "name",
                                Value::from(format!("{name}_{index_name}").as_str()),
                            );
                            index.insert("options", Value::Array(options));
                        }
                        indexes.push(index);
                    }
                }
            } else if util::isset(&mapping, "reference") && util::isset(&mapping, "targetDocument")
            {
                let store_as = util::string(&mapping, "storeAs").unwrap_or_default();
                for index in &mut indexes {
                    let mut keys = PhpArray::new();
                    for (key, value) in util::array(index, "keys").iter() {
                        let mut key = util::key_string(key);
                        if key == name {
                            key = hydrator::get_reference_field_name(&store_as, &key);
                        }
                        keys.insert(key.as_str(), value.clone());
                    }
                    index.insert("keys", Value::Array(keys));
                }
            }
        }
        Ok(indexes)
    }

    fn prepare_indexes(&self, class: &ClassMetadata) -> Result<Vec<PhpArray>, Thrown> {
        let persister = self
            .dm()?
            .get_unit_of_work()
            .get_document_persister(class.name())?;
        let indexes = class.read().indexes.clone();
        let mut prepared = Vec::new();
        for index in indexes {
            let mut keys = PhpArray::new();
            for (key, value) in util::array(&index, "keys").iter() {
                let key = persister.prepare_field_name(&util::key_string(key))?;
                let name = class
                    .read()
                    .field_mapping(&key)
                    .and_then(|m| util::string(m, "name"))
                    .unwrap_or(key);
                keys.insert(name.as_str(), value.clone());
            }
            let mut new_index = PhpArray::new();
            new_index.insert("keys", Value::Array(keys));
            new_index.insert("options", Value::Array(util::array(&index, "options")));
            prepared.push(new_index);
        }
        Ok(prepared)
    }

    /// `ensureDocumentIndexes($documentName, $maxTimeMs, $writeConcern,
    /// $background)`.
    pub fn ensure_document_indexes(
        &self,
        document_name: &str,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
        background: bool,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, true) {
            return Err(mongodb_exception::invalid_argument(
                "Cannot create document indexes for mapped super classes, embedded documents or query result documents.",
            ));
        }
        if class.read().is_file {
            ensure_grid_fs_indexes(&dm, &class, max_time_ms, write_concern, background)?;
        }
        let indexes = self.get_document_indexes(document_name)?;
        if indexes.is_empty() {
            return Ok(());
        }
        let collection = dm.get_document_collection(class.name())?;
        for index in indexes {
            let mut options = util::array(&index, "options");
            if !options.contains_key(&Key::from("background")) {
                options.insert("background", Value::Bool(background));
            }
            collection.create_index(
                &Value::Array(util::array(&index, "keys")),
                &write_options(max_time_ms, write_concern, options),
            )?;
        }
        Ok(())
    }

    /// `deleteIndexes($maxTimeMs, $writeConcern)`.
    pub fn delete_indexes(
        &self,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            if skipped(&class, true) {
                continue;
            }
            self.delete_document_indexes(class.name(), max_time_ms, write_concern)?;
        }
        Ok(())
    }

    /// `deleteDocumentIndexes($documentName, $maxTimeMs, $writeConcern)`.
    pub fn delete_document_indexes(
        &self,
        document_name: &str,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, true) {
            return Err(mongodb_exception::invalid_argument(
                "Cannot delete document indexes for mapped super classes, embedded documents or query result documents.",
            ));
        }
        dm.get_document_collection(document_name)?
            .drop_indexes(&write_options(max_time_ms, write_concern, PhpArray::new()))
    }

    /// `createCollections($maxTimeMs, $writeConcern)`.
    pub fn create_collections(
        &self,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        let mut single_inheritance_processed: Vec<String> = Vec::new();
        for class in self.all_metadata()? {
            if skipped(&class, false) {
                continue;
            }
            let (inheritance, collection) = {
                let info = class.read();
                (info.inheritance_type, info.collection.clone())
            };
            if inheritance == INHERITANCE_TYPE_SINGLE_COLLECTION {
                if single_inheritance_processed.contains(&collection) {
                    continue;
                }
                single_inheritance_processed.push(collection);
            }
            self.create_document_collection(class.name(), max_time_ms, write_concern)?;
        }
        Ok(())
    }

    /// `createDocumentCollection($documentName, $maxTimeMs,
    /// $writeConcern)`.
    pub fn create_document_collection(
        &self,
        document_name: &str,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, false) {
            return Err(mongodb_exception::invalid_argument(
                "Cannot create document collection for mapped super classes, embedded documents or query result documents.",
            ));
        }
        let database = dm.get_document_database(document_name)?;
        let write = |options| write_options(max_time_ms, write_concern, options);
        let info = class.read().clone();
        if info.is_view {
            let root_class = info.root_class.as_deref().unwrap_or_default();
            let builder = dm.create_aggregation_builder(root_class)?;
            let repository = dm.get_repository(class.name())?;
            repository.call("createViewAggregation", &[(&builder).into()])?;
            database.command(
                &Value::Array(php_array! {
                    "create" => info.collection.as_str(),
                    "viewOn" => dm.get_document_collection(root_class)?.collection_name(),
                    "pipeline" => PhpArray::list(builder.get_pipeline()?),
                }),
                &write(PhpArray::new()),
            )?;
            return Ok(());
        }
        if info.is_file {
            let bucket = info.get_bucket_name().unwrap_or_default();
            for part in ["files", "chunks"] {
                database.create_collection(&format!("{bucket}.{part}"), &write(PhpArray::new()))?;
            }
            return Ok(());
        }
        let mut options = php_array! {
            "capped" => info.collection_capped,
            "size" => info.collection_size.map_or(Value::Null, Value::Int),
            "max" => info.collection_max.map_or(Value::Null, Value::Int),
        };
        if !info.validator.is_null() {
            options.insert("validator", info.validator.clone());
            options.insert("validationAction", info.validation_action.as_str().into());
            options.insert("validationLevel", info.validation_level.as_str().into());
        }
        if let Some(time_series) = &info.time_series_options {
            options.insert("timeseries", time_series_options(time_series).into());
            if let Some(seconds) = time_series.expire_after_seconds.filter(|s| *s != 0) {
                options.insert("expireAfterSeconds", Value::Int(seconds));
            }
        }
        // Encryption is enabled only if the KMS provider is set and at least
        // one field is encrypted.
        let configuration = dm.get_configuration();
        if let Some(kms_provider) = configuration.get_default_kms_provider()
            && let Some(fields) = EncryptedFieldsMapGenerator::new(&**dm.get_metadata_factory())
                .get_encrypted_fields_for_class(class.name())?
        {
            options.insert("encryptedFields", fields.into());
            database.create_encrypted_collection(
                &info.collection,
                &*dm.get_client_encryption()?,
                &kms_provider,
                configuration.get_default_master_key()?.as_ref(),
                &write(options),
            )?;
            return Ok(());
        }
        database.create_collection(&info.collection, &write(options))
    }

    /// `dropCollections($maxTimeMs, $writeConcern)`.
    pub fn drop_collections(
        &self,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            if skipped(&class, false) {
                continue;
            }
            self.drop_document_collection(class.name(), max_time_ms, write_concern)?;
        }
        Ok(())
    }

    /// `dropDocumentCollection($documentName, $maxTimeMs, $writeConcern)`.
    pub fn drop_document_collection(
        &self,
        document_name: &str,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, false) {
            return Err(mongodb_exception::invalid_argument(
                "Cannot delete document indexes for mapped super classes, embedded documents or query result documents.",
            ));
        }
        let options = write_options(max_time_ms, write_concern, PhpArray::new());
        dm.get_document_collection(document_name)?.drop(&options)?;
        if class.read().is_file {
            chunks_collection(&dm, document_name)?.drop(&options)?;
        }
        Ok(())
    }

    /// `dropDatabases($maxTimeMs, $writeConcern)`.
    pub fn drop_databases(
        &self,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            if skipped(&class, false) {
                continue;
            }
            self.drop_document_database(class.name(), max_time_ms, write_concern)?;
        }
        Ok(())
    }

    /// `dropDocumentDatabase($documentName, $maxTimeMs, $writeConcern)`.
    pub fn drop_document_database(
        &self,
        document_name: &str,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, false) {
            return Err(mongodb_exception::invalid_argument(
                "Cannot drop document database for mapped super classes, embedded documents or query result documents.",
            ));
        }
        dm.get_document_database(document_name)?
            .drop(&write_options(max_time_ms, write_concern, PhpArray::new()))
    }
}

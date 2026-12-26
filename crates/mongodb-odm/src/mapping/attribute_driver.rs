//! `Doctrine\ODM\MongoDB\Mapping\Driver\AttributeDriver`: class metadata
//! from the mapping attributes (declared with
//! [`attributes::register_attributes`]).
//!
//! Upstream: doctrine/mongodb-odm src/Mapping/Driver/AttributeDriver.php src/Mapping/Driver/AttributeReader.php

#![expect(
    clippy::disallowed_types,
    reason = "class information is shared with persistence's class table"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_persistence::mapping::driver::{
    ClassLocator, ColocatedMappingDriver, MappingDriver,
};
use php2rs_doctrine_persistence::php_reflection::{self, ClassInfo, ReflectionProperty};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::{Document, TypeMap};

use crate::mapping::attributes::{self, Index, MappingAttribute, SearchIndex, Validation};
use crate::mapping::class_metadata::{
    CHANGETRACKING_DEFERRED_EXPLICIT, CHANGETRACKING_DEFERRED_IMPLICIT, CHANGETRACKING_NOTIFY,
    ClassMetadata, ClassMetadataInfo, INHERITANCE_TYPE_COLLECTION_PER_CLASS, INHERITANCE_TYPE_NONE,
    INHERITANCE_TYPE_SINGLE_COLLECTION,
};
use crate::mapping::mapping_exception;
use crate::{deprecation, util};

/// `AttributeDriver`.
pub struct AttributeDriver {
    colocated: ColocatedMappingDriver,
}

impl fmt::Debug for AttributeDriver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AttributeDriver").finish_non_exhaustive()
    }
}

impl AttributeDriver {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\AttributeDriver";

    /// `new AttributeDriver($paths)`.
    pub fn new(paths: &[String]) -> Self {
        let colocated = ColocatedMappingDriver::new(Self::CLASS);
        colocated.add_paths(paths);
        Self { colocated }
    }

    /// `new AttributeDriver($classLocator)`: the classes a locator (such
    /// as persistence's `ClassNames`) lists.
    pub fn with_class_locator(class_locator: Arc<dyn ClassLocator>) -> Self {
        let colocated = ColocatedMappingDriver::new(Self::CLASS);
        colocated.set_class_locator(class_locator);
        Self { colocated }
    }

    /// The `ColocatedMappingDriver` methods (paths, exclude paths, class
    /// locator).
    pub const fn colocated(&self) -> &ColocatedMappingDriver {
        &self.colocated
    }

    /// `isTransient($className)`: no `AbstractDocument` attribute.
    pub fn is_transient_class(class_name: &str) -> bool {
        !attributes::class_attributes(class_name)
            .iter()
            .any(|a| a.document_short_name().is_some())
    }

    /// `loadMetadataForClass()` on the ODM's class metadata.
    #[expect(
        clippy::too_many_lines,
        reason = "one function upstream; kept in its order"
    )]
    pub fn load(class_name: &str, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
        let class_attributes = attributes::class_attributes(&metadata.name);
        let mut document_attribute: Option<&MappingAttribute> = None;
        for attribute in &class_attributes {
            if let Some(short) = attribute.document_short_name() {
                if let Some(first) =
                    document_attribute.and_then(MappingAttribute::document_short_name)
                {
                    return Err(
                        mapping_exception::class_can_only_be_mapped_by_one_abstract_document(
                            class_name, first, short,
                        ),
                    );
                }
                document_attribute = Some(attribute);
            }
            match attribute {
                MappingAttribute::Index(index) => add_index(metadata, index, PhpArray::new()),
                MappingAttribute::Indexes(indexes) => {
                    deprecation::trigger(
                        "2.2",
                        &format!(
                            "The \"@Indexes\" attribute used in class \"{class_name}\" is deprecated. Specify all \"@Index\" and \"@UniqueIndex\" attributes on the class."
                        ),
                    )?;
                    for index in indexes {
                        add_index(metadata, index, PhpArray::new());
                    }
                }
                MappingAttribute::SearchIndex(index) => add_search_index(metadata, index)?,
                MappingAttribute::VectorSearchIndex(index) => {
                    let definition = php_array! { "fields" => index.fields.clone() };
                    metadata.add_search_index(definition, index.name.as_deref(), "vectorSearch")?;
                }
                MappingAttribute::Validation(validation) => {
                    set_validation(class_name, metadata, validation)?;
                }
                MappingAttribute::Encrypt(_) => metadata.is_encrypted = true,
                MappingAttribute::InheritanceType(value) => {
                    metadata.inheritance_type = match value.as_str() {
                        "NONE" => INHERITANCE_TYPE_NONE,
                        "SINGLE_COLLECTION" => INHERITANCE_TYPE_SINGLE_COLLECTION,
                        "COLLECTION_PER_CLASS" => INHERITANCE_TYPE_COLLECTION_PER_CLASS,
                        other => return Err(undefined_constant("INHERITANCE_TYPE_", other)),
                    };
                }
                MappingAttribute::DiscriminatorField(value) => {
                    metadata.set_discriminator_field(Some(value))?;
                }
                MappingAttribute::DiscriminatorMap(value) => {
                    metadata.set_discriminator_map(value)?;
                }
                MappingAttribute::DiscriminatorValue(value) => {
                    metadata.set_discriminator_value(value)?;
                }
                MappingAttribute::ChangeTrackingPolicy(value) => {
                    metadata.change_tracking_policy = match value.as_str() {
                        "DEFERRED_IMPLICIT" => CHANGETRACKING_DEFERRED_IMPLICIT,
                        "DEFERRED_EXPLICIT" => CHANGETRACKING_DEFERRED_EXPLICIT,
                        "NOTIFY" => CHANGETRACKING_NOTIFY,
                        other => return Err(undefined_constant("CHANGETRACKING_", other)),
                    };
                }
                MappingAttribute::DefaultDiscriminatorValue(value) => {
                    metadata.set_default_discriminator_value(Some(value))?;
                }
                MappingAttribute::ReadPreference(value, tags) => {
                    metadata.read_preference = Some(value.clone());
                    metadata.read_preference_tags = tags.clone().unwrap_or_default();
                }
                _ => {}
            }
        }

        let Some(document_attribute) = document_attribute else {
            return Err(mapping_exception::class_is_not_a_valid_document(class_name));
        };
        match document_attribute {
            MappingAttribute::MappedSuperclass(superclass) => {
                metadata.is_mapped_superclass = true;
                if let Some(collection) = &superclass.collection {
                    metadata.set_collection(&Value::from(collection.as_str()))?;
                }
                if let Some(repository_class) = &superclass.repository_class {
                    metadata.set_custom_repository_class(Some(repository_class));
                }
            }
            MappingAttribute::EmbeddedDocument(_) => metadata.is_embedded_document = true,
            MappingAttribute::QueryResultDocument(_) => metadata.is_query_result_document = true,
            MappingAttribute::Document(document) => {
                if let Some(db) = &document.db {
                    metadata.db = Some(db.clone());
                }
                if !document.collection.is_null() {
                    metadata.set_collection(&document.collection)?;
                }
                if let Some(repository_class) = &document.repository_class {
                    metadata.set_custom_repository_class(Some(repository_class));
                }
                if !document.write_concern.is_null() {
                    metadata.write_concern = document.write_concern.clone();
                }
                indexes_parameter("Document", class_name, &document.indexes)?;
                for index in &document.indexes {
                    add_index(metadata, index, PhpArray::new());
                }
                if document.read_only {
                    metadata.is_read_only = true;
                }
            }
            MappingAttribute::View(view) => {
                let Some(root_class) = view.root_class.as_deref().filter(|c| !c.is_empty()) else {
                    return Err(mapping_exception::view_without_root_class(class_name));
                };
                if !php_reflection::class_exists(root_class) {
                    return Err(mapping_exception::view_root_class_not_found(
                        class_name, root_class,
                    ));
                }
                metadata.mark_view_of(root_class);
                if let Some(db) = &view.db {
                    metadata.db = Some(db.clone());
                }
                if let Some(name) = &view.view {
                    metadata.set_collection(&Value::from(name.as_str()))?;
                }
                if let Some(repository_class) = &view.repository_class {
                    metadata.set_custom_repository_class(Some(repository_class));
                }
            }
            MappingAttribute::File(file) => {
                metadata.is_file = true;
                if file.chunk_size_bytes.is_some() {
                    metadata.chunk_size_bytes = file.chunk_size_bytes;
                }
                if let Some(db) = &file.db {
                    metadata.db = Some(db.clone());
                }
                if let Some(bucket_name) = &file.bucket_name {
                    metadata.set_bucket_name(bucket_name);
                }
                if let Some(repository_class) = &file.repository_class {
                    metadata.set_custom_repository_class(Some(repository_class));
                }
                if !file.write_concern.is_null() {
                    metadata.write_concern = file.write_concern.clone();
                }
                indexes_parameter("File", class_name, &file.indexes)?;
                for index in &file.indexes {
                    add_index(metadata, index, PhpArray::new());
                }
                if file.read_only {
                    metadata.is_read_only = true;
                }
            }
            _ => {}
        }

        for property in properties(&metadata.name) {
            let inherited = metadata
                .field_mapping(property.get_name())
                .is_some_and(|m| util::isset(m, "inherited"));
            if (metadata.is_mapped_superclass && !property.is_private())
                || (inherited && property.class() != metadata.name)
            {
                continue;
            }
            let mut indexes: Vec<Index> = Vec::new();
            let mut mapping = PhpArray::new();
            mapping.insert("fieldName", Value::from(property.get_name()));
            let mut field_attribute = None;
            for attribute in attributes::property_attributes(property.class(), property.get_name())
            {
                match attribute {
                    MappingAttribute::Field(field) => field_attribute = Some(field),
                    MappingAttribute::Index(index) => indexes.push(index),
                    MappingAttribute::Indexes(list) => {
                        deprecation::trigger(
                            "2.2",
                            &format!(
                                "The \"@Indexes\" attribute used in property \"{}\" of class \"{class_name}\" is deprecated. Specify all \"@Index\" and \"@UniqueIndex\" attributes on the class.",
                                property.get_name()
                            ),
                        )?;
                        indexes.extend(list);
                    }
                    MappingAttribute::Encrypt(encrypt) => {
                        mapping.insert("encrypt", Value::Array(encrypt.to_array()?));
                    }
                    MappingAttribute::AlsoLoad(also_load) => {
                        let fields = match also_load.value {
                            Value::Array(fields) => fields,
                            other => PhpArray::list([other]),
                        };
                        mapping.insert("alsoLoadFields", Value::Array(fields));
                    }
                    MappingAttribute::Version => {
                        mapping.insert("version", Value::Bool(true));
                    }
                    MappingAttribute::Lock => {
                        mapping.insert("lock", Value::Bool(true));
                    }
                    _ => {}
                }
            }
            if let Some(field_attribute) = field_attribute {
                for (key, value) in field_attribute.to_array().iter() {
                    mapping.insert(key.clone(), value.clone());
                }
                metadata.map_field(mapping.clone())?;
            }
            for index in indexes {
                let name = match util::get(&mapping, "name") {
                    Value::Null => util::get(&mapping, "fieldName"),
                    name => name,
                };
                let order = if index.order.is_truthy() {
                    index.order.clone()
                } else {
                    Value::from("asc")
                };
                let mut keys = PhpArray::new();
                keys.insert(util::to_string(&name)?, order);
                add_index(metadata, &index, keys);
            }
        }

        for attribute in &class_attributes {
            if let MappingAttribute::ShardKey(shard_key) = attribute {
                let mut options = PhpArray::new();
                if let Some(unique) = shard_key.unique {
                    options.insert("unique", Value::Bool(unique));
                }
                if let Some(chunks) = shard_key.num_initial_chunks {
                    options.insert("numInitialChunks", Value::Int(chunks));
                }
                metadata.set_shard_key(&shard_key.keys, options)?;
                break;
            }
        }
        for attribute in &class_attributes {
            if let MappingAttribute::TimeSeries(options) = attribute {
                metadata.mark_as_time_series(options.clone())?;
                break;
            }
        }

        let has_lifecycle_callbacks = class_attributes
            .iter()
            .any(|a| matches!(a, MappingAttribute::HasLifecycleCallbacks));
        for (method, method_attributes) in attributes::method_attributes(&metadata.name) {
            for attribute in method_attributes {
                if let MappingAttribute::AlsoLoad(also_load) = &attribute {
                    let fields = match &also_load.value {
                        Value::Array(fields) => fields
                            .values()
                            .map(|v| util::to_string(v).map(|s| s.to_string_lossy().into_owned()))
                            .collect::<Result<Vec<_>, _>>()?,
                        other => vec![util::to_string(other)?.to_string_lossy().into_owned()],
                    };
                    metadata.register_also_load_method(&method, fields);
                }
                if !has_lifecycle_callbacks {
                    continue;
                }
                if let MappingAttribute::LifecycleCallback(event) = attribute {
                    metadata.add_lifecycle_callback(&method, event);
                }
            }
        }
        Ok(())
    }
}

fn undefined_constant(prefix: &str, name: &str) -> Thrown {
    Thrown::new(
        "Error",
        format!(
            "Undefined constant {}::{prefix}{name}",
            ClassMetadata::CLASS
        ),
        0,
    )
}

/// `addSearchIndex($class, $index)`.
fn add_search_index(metadata: &mut ClassMetadataInfo, index: &SearchIndex) -> Result<(), Thrown> {
    let mut mappings = PhpArray::new();
    if let Some(dynamic) = index.dynamic {
        mappings.insert("dynamic", Value::Bool(dynamic));
    }
    if let Some(fields) = &index.fields {
        mappings.insert("fields", Value::Array(fields.clone()));
    }
    let mut definition = PhpArray::new();
    if !mappings.is_empty() {
        definition.insert("mappings", Value::Array(mappings));
    }
    for (key, value) in [
        ("analyzer", util::nullable(index.analyzer.as_deref())),
        (
            "searchAnalyzer",
            util::nullable(index.search_analyzer.as_deref()),
        ),
        ("analyzers", util::nullable(index.analyzers.clone())),
        ("storedSource", index.stored_source.clone()),
        ("synonyms", util::nullable(index.synonyms.clone())),
    ] {
        if !value.is_null() {
            definition.insert(key, value);
        }
    }
    metadata.add_search_index(definition, index.name.as_deref(), "search")
}

fn set_validation(
    class_name: &str,
    metadata: &mut ClassMetadataInfo,
    validation: &Validation,
) -> Result<(), Thrown> {
    if let Some(validator) = &validation.validator {
        let document = Document::from_json(validator.as_bytes()).map_err(|error| {
            mapping_exception::schema_validation_error(
                error.code,
                &error.message.to_string_lossy(),
                class_name,
                "validator",
            )
        })?;
        metadata.validator = document.to_php(&TypeMap::from_value(None)?)?;
    }
    if let Some(action) = &validation.action {
        metadata.validation_action.clone_from(action);
    }
    if let Some(level) = &validation.level {
        metadata.validation_level.clone_from(level);
    }
    Ok(())
}

/// `addIndex($class, $index, $keys)`.
fn add_index(metadata: &mut ClassMetadataInfo, index: &Index, mut keys: PhpArray) {
    for (key, value) in index.keys.iter() {
        if let Key::Int(_) = key {
            // `$array[] = $value` after the last integer key.
            let _ = keys.push(value.clone());
        } else {
            keys.insert(key.clone(), value.clone());
        }
    }
    let mut options = PhpArray::new();
    if let Some(name) = &index.name {
        options.insert("name", Value::from(name.as_str()));
    }
    if let Some(background) = index.background {
        options.insert("background", Value::Bool(background));
    }
    options.insert("unique", Value::Bool(index.unique));
    options.insert("sparse", Value::Bool(index.sparse));
    if let Some(expire) = index.expire_after_seconds {
        options.insert("expireAfterSeconds", Value::Int(expire));
    }
    if !index.partial_filter_expression.is_empty() {
        options.insert(
            "partialFilterExpression",
            Value::Array(index.partial_filter_expression.clone()),
        );
    }
    for (key, value) in index.options.iter() {
        if let Key::Int(_) = key {
            // `$array[] = $value` after the last integer key.
            let _ = options.push(value.clone());
        } else {
            options.insert(key.clone(), value.clone());
        }
    }
    metadata.add_index(&keys, options);
}

/// `ReflectionClass::getProperties()`: the class's own properties, then
/// the non-private ones its parents declare.
fn properties(class_name: &str) -> Vec<ReflectionProperty> {
    let mut properties: Vec<ReflectionProperty> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut current: Option<Arc<ClassInfo>> = php_reflection::class_info(class_name);
    let mut first = true;
    let mut depth = 0;
    while let Some(info) = current {
        for property in info.properties() {
            if seen.iter().any(|name| name == property.name()) {
                continue;
            }
            let Ok(reflection) = ReflectionProperty::new(info.name(), property.name()) else {
                continue;
            };
            if reflection.is_static() || (!first && reflection.is_private()) {
                continue;
            }
            seen.push(property.name().to_owned());
            properties.push(reflection);
        }
        first = false;
        depth += 1;
        current = info
            .parent()
            .filter(|_| depth < 64)
            .and_then(php_reflection::class_info);
    }
    properties
}

impl MappingDriver for AttributeDriver {
    fn load_metadata_for_class(
        &self,
        class_name: &str,
        metadata: &dyn PersistenceClassMetadata,
    ) -> Result<(), Thrown> {
        let Some(metadata) = metadata.downcast_ref::<ClassMetadata>() else {
            return Err(Thrown::new(
                "TypeError",
                format!(
                    "{}::loadMetadataForClass(): Argument #2 ($metadata) must be of type {}",
                    Self::CLASS,
                    ClassMetadata::CLASS
                ),
                0,
            ));
        };
        let mut info = metadata.write();
        Self::load(class_name, &mut info)
    }

    fn get_all_class_names(&self) -> Result<Vec<String>, Thrown> {
        self.colocated
            .get_all_class_names(|class| Ok(Self::is_transient_class(class)))
    }

    fn is_transient(&self, class_name: &str) -> Result<bool, Thrown> {
        Ok(Self::is_transient_class(class_name))
    }
}

/// The deprecation of the parameter `indexes` of `#[Document]` and `#[File]`.
fn indexes_parameter(attribute: &str, class_name: &str, indexes: &[Index]) -> Result<(), Thrown> {
    if indexes.is_empty() {
        return Ok(());
    }
    deprecation::trigger(
        "2.2",
        &format!(
            "The \"indexes\" parameter in the \"Doctrine\\ODM\\MongoDB\\Mapping\\Attribute\\{attribute}\" attribute for class \"{class_name}\" is deprecated. Specify all \"@Index\" and \"@UniqueIndex\" attributes on the class."
        ),
    )
}

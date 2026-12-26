//! `Doctrine\ODM\MongoDB\Mapping\Driver\XmlDriver`: class metadata from
//! XML files.
//!
//! The driver is a persistence [`FileDriver`] over [`XmlDriver`] (the
//! abstract methods); [`XmlDriver::create`] is the constructor, and
//! [`XmlDriver::simplified`] is the constructor of `SimplifiedXmlDriver`.
//!
//! Upstream: doctrine/mongodb-odm src/Mapping/Driver/XmlDriver.php src/Mapping/Driver/SimplifiedXmlDriver.php

#![expect(
    clippy::disallowed_types,
    reason = "persistence shares the locator of the files"
)]

use std::fs;
use std::sync::{Arc, OnceLock};

use php2rs_compatibility_tools::dom::Schema;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, numeric, ops, php_array};
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_persistence::mapping::driver::{
    FileDriver, FileDriverImpl, FileDriverLocator, FileLocator, SymfonyFileLocator,
};
use php2rs_doctrine_persistence::php_reflection;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::{Document, TypeMap};

use crate::mapping::attributes::EncryptQuery;
use crate::mapping::class_metadata::{
    CHANGETRACKING_DEFERRED_EXPLICIT, CHANGETRACKING_DEFERRED_IMPLICIT, CHANGETRACKING_NOTIFY,
    ClassMetadata, ClassMetadataInfo, INHERITANCE_TYPE_COLLECTION_PER_CLASS, INHERITANCE_TYPE_NONE,
    INHERITANCE_TYPE_SINGLE_COLLECTION, TimeSeries,
};
use crate::mapping::mapping_exception;
use crate::mapping::xml_element::XmlElement;
use crate::{event, util};

/// `doctrine-mongo-mapping.xsd`, which `validateSchema()` reads.
const MAPPING_XSD: &[u8] = include_bytes!("../../doctrine-mongo-mapping.xsd");

/// The elements of a mapping file that map a class.
const DOCUMENT_ELEMENTS: [&str; 6] = [
    "document",
    "embedded-document",
    "mapped-superclass",
    "query-result-document",
    "view",
    "gridfs-file",
];

/// `XmlDriver::DEFAULT_GRIDFS_MAPPINGS`: the element, the name and the type.
const DEFAULT_GRIDFS_MAPPINGS: [(&str, &str, &str); 4] = [
    ("length", "length", "int"),
    ("chunk-size", "chunkSize", "int"),
    ("filename", "filename", "string"),
    ("upload-date", "uploadDate", "date"),
];

/// The attributes of `<field>` that a search index takes as options.
const SEARCH_INDEX_FIELD_OPTIONS: [&str; 19] = [
    "type",
    // https://www.mongodb.com/docs/atlas/atlas-search/field-types/autocomplete-type/
    "maxGrams",
    "minGrams",
    "tokenization",
    "foldDiacritics",
    // https://www.mongodb.com/docs/atlas/atlas-search/field-types/document-type/
    // https://www.mongodb.com/docs/atlas/atlas-search/field-types/embedded-documents-type/
    "dynamic",
    // https://www.mongodb.com/docs/atlas/atlas-search/field-types/geo-type/
    "indexShapes",
    // https://www.mongodb.com/docs/atlas/atlas-search/field-types/knn-vector/
    "dimensions",
    "similarity",
    // https://www.mongodb.com/docs/atlas/atlas-search/field-types/number-type/
    // https://www.mongodb.com/docs/atlas/atlas-search/field-types/number-facet-type/
    "representation",
    "indexIntegers",
    "indexDoubles",
    // https://www.mongodb.com/docs/atlas/atlas-search/field-types/string-type/
    "analyzer",
    "searchAnalyzer",
    "indexOptions",
    "store",
    "ignoreAbove",
    "norms",
    // https://www.mongodb.com/docs/atlas/atlas-search/field-types/token-type/
    "normalizer",
];

/// The abstract methods of `XmlDriver`, over a persistence [`FileDriver`].
#[derive(Debug)]
pub struct XmlDriver(());

impl XmlDriver {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\XmlDriver";

    /// `XmlDriver::DEFAULT_FILE_EXTENSION`.
    pub const DEFAULT_FILE_EXTENSION: &'static str = ".dcm.xml";

    /// `SimplifiedXmlDriver::DEFAULT_FILE_EXTENSION`.
    pub const SIMPLIFIED_DEFAULT_FILE_EXTENSION: &'static str = ".mongodb-odm.xml";

    /// `new XmlDriver($locator, $fileExtension)`.
    pub fn create(locator: impl Into<FileDriverLocator>, file_extension: &str) -> FileDriver<Self> {
        FileDriver::new(Self(()), locator, Some(file_extension))
    }

    /// `new SimplifiedXmlDriver($prefixes, $fileExtension)`: a
    /// [`SymfonyFileLocator`] over the directories and their namespaces.
    ///
    /// # Errors
    ///
    /// The locator refuses the prefixes.
    pub fn simplified(
        prefixes: &[(String, String)],
        file_extension: &str,
    ) -> Result<FileDriver<Self>, Thrown> {
        let locator: Arc<dyn FileLocator> = Arc::new(SymfonyFileLocator::new(
            prefixes.to_vec(),
            Some(file_extension),
            ".",
        )?);
        Ok(Self::create(locator, file_extension))
    }

    /// `loadMetadataForClass()` on the ODM's class metadata.
    ///
    /// # Errors
    ///
    /// The file does not map the class, or the mapping is not valid.
    pub fn load(
        driver: &FileDriver<Self>,
        class_name: &str,
        metadata: &mut ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        let xml_root = driver.get_element(class_name)?;
        load_kind(class_name, metadata, &xml_root)?;
        load_collection(metadata, &xml_root)?;
        load_inheritance(metadata, &xml_root)?;
        load_indexes(metadata, &xml_root)?;
        load_validation(class_name, metadata, &xml_root)?;
        if xml_root.attr("read-only") == Some("true") {
            metadata.is_read_only = true;
        }
        if let Some(read_preference) = xml_root.child("read-preference") {
            set_read_preference(metadata, &read_preference);
        }
        load_fields(metadata, &xml_root)?;

        for (name, kind) in [("embed-one", "one"), ("embed-many", "many")] {
            for embed in xml_root.children_named(name) {
                add_embed_mapping(metadata, &embed, embed.string("field"), kind)?;
            }
        }
        for (name, kind) in [("reference-many", "many"), ("reference-one", "one")] {
            for reference in xml_root.children_named(name) {
                add_reference_mapping(metadata, &reference, kind)?;
            }
        }

        for callback in xml_root.grandchildren("lifecycle-callbacks", "lifecycle-callback") {
            metadata.add_lifecycle_callback(
                callback.string("method"),
                lifecycle_event(callback.string("type"))?,
            );
        }
        for method in xml_root.grandchildren("also-load-methods", "also-load-method") {
            metadata.register_also_load_method(
                method.string("method"),
                vec![method.string("field").to_owned()],
            );
        }
        if let Some(time_series) = xml_root.child("time-series") {
            metadata.mark_as_time_series(time_series_options(&time_series)?)?;
        }
        Ok(())
    }
}

/// `(int) $value`.
fn int(value: &str) -> i64 {
    ops::to_int(&Value::from(value))
}

/// `isset($attributes[$name]) ? (string) $attributes[$name] : null`.
fn nullable(element: &XmlElement, name: &str) -> Value {
    util::nullable(element.attr(name))
}

/// `isset($attributes[$name]) ? (int) $attributes[$name] : null`.
fn nullable_int(element: &XmlElement, name: &str) -> Value {
    util::nullable(element.attr(name).map(int))
}

/// `isset($attributes[$name]) ? ((string) $attributes[$name] === 'true') : false`.
fn flag(element: &XmlElement, name: &str) -> bool {
    element.attr(name) == Some("true")
}

/// `explode(',', $value)`.
fn explode(value: &str) -> PhpArray {
    PhpArray::list(value.split(',').map(Value::from))
}

fn undefined_constant(class: &str, name: &str) -> Thrown {
    Thrown::new("Error", format!("Undefined constant {class}::{name}"), 0)
}

/// `constant('Doctrine\ODM\MongoDB\Events::' . $type)`.
fn lifecycle_event(kind: &str) -> Result<&'static str, Thrown> {
    [
        event::PRE_REMOVE,
        event::POST_REMOVE,
        event::PRE_PERSIST,
        event::POST_PERSIST,
        event::PRE_UPDATE,
        event::POST_UPDATE,
        event::PRE_LOAD,
        event::POST_LOAD,
        event::LOAD_CLASS_METADATA,
        event::ON_CLASS_METADATA_NOT_FOUND,
        event::PRE_FLUSH,
        event::ON_FLUSH,
        event::POST_FLUSH,
        event::ON_CLEAR,
        event::DOCUMENT_NOT_FOUND,
        event::POST_COLLECTION_LOAD,
    ]
    .into_iter()
    .find(|event| *event == kind)
    .ok_or_else(|| undefined_constant("Doctrine\\ODM\\MongoDB\\Events", kind))
}

/// What kind of document the element maps.
fn load_kind(
    class_name: &str,
    metadata: &mut ClassMetadataInfo,
    xml_root: &XmlElement,
) -> Result<(), Thrown> {
    let repository_class = xml_root.attr("repository-class");
    match xml_root.get_name() {
        "mapped-superclass" => {
            metadata.set_custom_repository_class(repository_class);
            metadata.is_mapped_superclass = true;
            return Ok(());
        }
        "embedded-document" => {
            metadata.is_embedded_document = true;
            metadata.is_encrypted |= xml_root.child("encrypt").is_some();
            return Ok(());
        }
        "query-result-document" => {
            metadata.is_query_result_document = true;
            return Ok(());
        }
        _ => {}
    }
    if repository_class.is_some() {
        metadata.set_custom_repository_class(repository_class);
    }
    match xml_root.get_name() {
        "view" => {
            let Some(root_class) = xml_root.attr("root-class") else {
                return Err(mapping_exception::view_without_root_class(class_name));
            };
            if !php_reflection::class_exists(root_class) {
                return Err(mapping_exception::view_root_class_not_found(
                    class_name, root_class,
                ));
            }
            metadata.mark_view_of(root_class);
        }
        "gridfs-file" => {
            metadata.is_file = true;
            if let Some(size) = xml_root.attr("chunk-size-bytes") {
                metadata.set_chunk_size_bytes(int(size));
            }
        }
        _ => {}
    }
    Ok(())
}

/// The database, the collection and the write concern.
fn load_collection(metadata: &mut ClassMetadataInfo, xml_root: &XmlElement) -> Result<(), Thrown> {
    if let Some(db) = xml_root.attr("db") {
        metadata.set_database(Some(db));
    }
    if let Some(collection) = xml_root.attr("collection") {
        if let Some(capped) = xml_root.attr("capped-collection") {
            let mut config = php_array! {
                "name" => collection,
                "capped" => Value::from(capped).is_truthy(),
            };
            for (attribute, key) in [
                ("capped-collection-max", "max"),
                ("capped-collection-size", "size"),
            ] {
                if let Some(value) = xml_root.attr(attribute) {
                    config.insert(key, Value::Int(int(value)));
                }
            }
            metadata.set_collection(&Value::Array(config))?;
        } else {
            metadata.set_collection(&Value::from(collection))?;
        }
    }
    if let Some(bucket_name) = xml_root.attr("bucket-name") {
        metadata.set_bucket_name(bucket_name);
    }
    if let Some(view) = xml_root.attr("view") {
        metadata.set_collection(&Value::from(view))?;
    }
    if let Some(write_concern) = xml_root.attr("write-concern") {
        metadata.set_write_concern(if numeric::is_numeric(write_concern.as_bytes()) {
            Value::Int(int(write_concern))
        } else {
            Value::from(write_concern)
        });
    }
    Ok(())
}

/// The inheritance, the change tracking policy and the discriminator.
fn load_inheritance(metadata: &mut ClassMetadataInfo, xml_root: &XmlElement) -> Result<(), Thrown> {
    if let Some(inheritance_type) = xml_root.attr("inheritance-type") {
        metadata.inheritance_type = match inheritance_type {
            "NONE" => INHERITANCE_TYPE_NONE,
            "SINGLE_COLLECTION" => INHERITANCE_TYPE_SINGLE_COLLECTION,
            "COLLECTION_PER_CLASS" => INHERITANCE_TYPE_COLLECTION_PER_CLASS,
            other => {
                return Err(undefined_constant(
                    ClassMetadata::CLASS,
                    &format!("INHERITANCE_TYPE_{other}"),
                ));
            }
        };
    }
    if let Some(policy) = xml_root.attr("change-tracking-policy") {
        metadata.change_tracking_policy = match policy.to_ascii_uppercase().as_str() {
            "DEFERRED_IMPLICIT" => CHANGETRACKING_DEFERRED_IMPLICIT,
            "DEFERRED_EXPLICIT" => CHANGETRACKING_DEFERRED_EXPLICIT,
            "NOTIFY" => CHANGETRACKING_NOTIFY,
            other => {
                return Err(undefined_constant(
                    ClassMetadata::CLASS,
                    &format!("CHANGETRACKING_{other}"),
                ));
            }
        };
    }
    if let Some(field) = xml_root.child("discriminator-field") {
        metadata.set_discriminator_field(Some(field.string("name")))?;
    }
    if xml_root.child("discriminator-map").is_some() {
        metadata.set_discriminator_map(&discriminator_map(xml_root))?;
    }
    if let Some(default) = xml_root.child("default-discriminator-value") {
        metadata.set_default_discriminator_value(Some(default.string("value")))?;
    }
    Ok(())
}

/// The classes of `<discriminator-map>` by value.
fn discriminator_map(element: &XmlElement) -> PhpArray {
    element
        .grandchildren("discriminator-map", "discriminator-mapping")
        .iter()
        .map(|mapping| {
            (
                Key::from(mapping.string("value")),
                Value::from(mapping.string("class")),
            )
        })
        .collect()
}

fn load_indexes(metadata: &mut ClassMetadataInfo, xml_root: &XmlElement) -> Result<(), Thrown> {
    for index in xml_root.grandchildren("indexes", "index") {
        add_index(metadata, &index);
    }
    for index in xml_root.grandchildren("search-indexes", "search-index") {
        add_search_index(metadata, &index)?;
    }
    for index in xml_root.grandchildren("vector-search-indexes", "vector-search-index") {
        add_vector_search_index(metadata, &index)?;
    }
    if let Some(shard_key) = xml_root.child("shard-key") {
        set_shard_key(metadata, &shard_key)?;
    }
    Ok(())
}

/// `<schema-validation>`.
fn load_validation(
    class_name: &str,
    metadata: &mut ClassMetadataInfo,
    xml_root: &XmlElement,
) -> Result<(), Thrown> {
    let Some(validation) = xml_root.child("schema-validation") else {
        return Ok(());
    };
    if let Some(action) = validation.attr("action") {
        metadata.set_validation_action(action);
    }
    if let Some(level) = validation.attr("level") {
        metadata.set_validation_level(level);
    }
    let validator = Document::from_json(validation.text().as_bytes()).map_err(|error| {
        mapping_exception::schema_validation_error(
            error.code,
            &error.message.to_string_lossy(),
            class_name,
            "schema-validation",
        )
    })?;
    metadata.set_validator(validator.to_php(&TypeMap::from_value(None)?)?);
    Ok(())
}

/// `<id>` and the `<field>` elements.
fn load_fields(metadata: &mut ClassMetadataInfo, xml_root: &XmlElement) -> Result<(), Thrown> {
    if let Some(field) = xml_root.child("id") {
        let mut mapping = php_array! { "id" => true, "fieldName" => "id" };
        for (key, value) in field.attributes() {
            mapping.insert(key, Value::from(value));
        }
        if let Some(name) = field.attr("field-name") {
            mapping.insert("fieldName", Value::from(name));
        }
        if field.attr("strategy").is_some() {
            let options: PhpArray = field
                .children_named("generator-option")
                .filter_map(|option| {
                    Some((
                        Key::from(option.attr("name")?),
                        option.attr("value")?.into(),
                    ))
                })
                .collect();
            mapping.insert("options", Value::Array(options));
        }
        add_field_mapping(metadata, mapping)?;
    }

    for field in xml_root.children_named("field") {
        let mut mapping = PhpArray::new();
        for (key, value) in field.attributes() {
            let value = match key {
                "reference" | "embed" | "unique" | "sparse" | "nullable" => {
                    Value::Bool(value == "true")
                }
                _ => Value::from(value),
            };
            mapping.insert(key, value);
        }
        if field.attr("not-saved").is_some() {
            mapping.insert("notSaved", Value::Bool(flag(&field, "not-saved")));
        }
        if let Some(enum_type) = field.attr("enum-type") {
            mapping.insert("enumType", Value::from(enum_type));
        }
        if let Some(name) = field.attr("field-name") {
            mapping.insert("fieldName", Value::from(name));
        }
        if let Some(fields) = field.attr("also-load") {
            mapping.insert("alsoLoadFields", Value::Array(explode(fields)));
        } else if field.attr("version").is_some() {
            mapping.insert("version", Value::Bool(flag(&field, "version")));
        } else if field.attr("lock").is_some() {
            mapping.insert("lock", Value::Bool(flag(&field, "lock")));
        }
        if let Some(encrypt) = field.child("encrypt") {
            mapping.insert("encrypt", Value::Array(encryption_mapping(&encrypt)?));
        }
        add_field_mapping(metadata, mapping)?;
    }

    add_grid_fs_mappings(metadata, xml_root)
}

/// `addFieldMapping()`.
fn add_field_mapping(metadata: &mut ClassMetadataInfo, mapping: PhpArray) -> Result<(), Thrown> {
    let set = |key: &str| {
        mapping
            .get(&Key::from(key))
            .filter(|value| !value.is_null())
            .cloned()
    };
    let Some(name) = set("name").or_else(|| set("fieldName")) else {
        return Err(Thrown::new(
            "InvalidArgumentException",
            "Cannot infer a MongoDB name from the mapping",
            0,
        ));
    };

    // Index this field if either "index", "unique", or "sparse" are set
    let index = ["index", "unique", "sparse"]
        .iter()
        .any(|key| set(key).is_some());
    let mut keys = PhpArray::new();
    keys.insert(
        Key::from(ops::to_string(&name)?),
        set("order").unwrap_or_else(|| Value::from("asc")),
    );
    let mut options = PhpArray::new();
    if let Some(background) = set("background") {
        options.insert("background", Value::Bool(background.is_truthy()));
    }
    if let Some(name) = set("index-name") {
        options.insert("name", name);
    }
    for key in ["sparse", "unique"] {
        if let Some(value) = set(key) {
            options.insert(key, Value::Bool(value.is_truthy()));
        }
    }

    metadata.map_field(mapping)?;
    if index {
        metadata.add_index(&keys, options);
    }
    Ok(())
}

/// What an embedded document and a reference have in common, after their
/// first keys.
fn add_association_options(mapping: &mut PhpArray, element: &XmlElement) -> Result<(), Thrown> {
    if let Some(name) = element.attr("field-name") {
        mapping.insert("fieldName", Value::from(name));
    }
    if let Some(field) = element.child("discriminator-field") {
        mapping.insert("discriminatorField", Value::from(field.string("name")));
    }
    let map = discriminator_map(element);
    if !map.is_empty() {
        mapping.insert("discriminatorMap", Value::Array(map));
    }
    if let Some(default) = element.child("default-discriminator-value") {
        mapping.insert(
            "defaultDiscriminatorValue",
            Value::from(default.string("value")),
        );
    }
    if let Some(encrypt) = element.child("encrypt") {
        mapping.insert("encrypt", Value::Array(encryption_mapping(&encrypt)?));
    }
    if element.attr("not-saved").is_some() {
        mapping.insert("notSaved", Value::Bool(flag(element, "not-saved")));
    }
    if let Some(fields) = element.attr("also-load") {
        mapping.insert("alsoLoadFields", Value::Array(explode(fields)));
    }
    Ok(())
}

/// The default strategy of an association of a kind.
fn default_strategy(kind: &str) -> &'static str {
    if kind == "one" { "set" } else { "pushAll" }
}

/// `addEmbedMapping()`; `field` is the name in the database.
fn add_embed_mapping(
    metadata: &mut ClassMetadataInfo,
    embed: &XmlElement,
    field: &str,
    kind: &str,
) -> Result<(), Thrown> {
    let mut mapping = php_array! {
        "type" => kind,
        "embedded" => true,
        "targetDocument" => nullable(embed, "target-document"),
        "collectionClass" => nullable(embed, "collection-class"),
        "name" => field,
        "strategy" => embed.attr("strategy").unwrap_or_else(|| default_strategy(kind)),
        "nullable" => flag(embed, "nullable"),
        "storeEmptyArray" => flag(embed, "store-empty-array"),
    };
    add_association_options(&mut mapping, embed)?;
    add_field_mapping(metadata, mapping)
}

/// `addReferenceMapping()`.
fn add_reference_mapping(
    metadata: &mut ClassMetadataInfo,
    reference: &XmlElement,
    kind: &str,
) -> Result<(), Thrown> {
    let mut cascade: Vec<String> = Vec::new();
    if let Some(element) = reference.child("cascade") {
        for child in element.children() {
            if !cascade.iter().any(|known| known == child.get_name()) {
                cascade.push(child.get_name().to_owned());
            }
        }
    }
    let cascade = match cascade.as_slice() {
        [one] => Value::from(one.as_str()),
        all => Value::Array(PhpArray::list(all.iter().map(|name| name.as_str().into()))),
    };
    let mut mapping = php_array! {
        "cascade" => cascade,
        "orphanRemoval" => flag(reference, "orphan-removal"),
        "type" => kind,
        "reference" => true,
        "storeAs" => reference.attr("store-as").unwrap_or("dbRef"),
        "targetDocument" => nullable(reference, "target-document"),
        "collectionClass" => nullable(reference, "collection-class"),
        "name" => reference.string("field"),
        "strategy" => reference.attr("strategy").unwrap_or_else(|| default_strategy(kind)),
        "inversedBy" => nullable(reference, "inversed-by"),
        "mappedBy" => nullable(reference, "mapped-by"),
        "repositoryMethod" => nullable(reference, "repository-method"),
        "limit" => nullable_int(reference, "limit"),
        "skip" => nullable_int(reference, "skip"),
        "prime" => PhpArray::new(),
        "nullable" => flag(reference, "nullable"),
        "storeEmptyArray" => flag(reference, "store-empty-array"),
    };
    let by_field = |name: &str, value: &str, default: &str| -> PhpArray {
        reference
            .grandchildren(name, name)
            .iter()
            .map(|element| {
                (
                    Key::from(element.string("field")),
                    Value::from(element.attr(value).unwrap_or(default)),
                )
            })
            .collect()
    };
    for (key, elements) in [
        ("sort", by_field("sort", "order", "asc")),
        ("criteria", by_field("criteria", "value", "")),
    ] {
        if !elements.is_empty() {
            mapping.insert(key, Value::Array(elements));
        }
    }
    let prime = reference.grandchildren("prime", "field");
    mapping.insert(
        "prime",
        Value::Array(PhpArray::list(
            prime.iter().map(|field| Value::from(field.string("name"))),
        )),
    );
    add_association_options(&mut mapping, reference)?;
    add_field_mapping(metadata, mapping)
}

/// The names of the `<key>` elements with their orders.
fn index_keys(element: &XmlElement) -> PhpArray {
    element
        .children_named("key")
        .map(|key| {
            (
                Key::from(key.string("name")),
                Value::from(key.attr("order").unwrap_or("asc")),
            )
        })
        .collect()
}

/// The `<option>` elements.
fn add_options(options: &mut PhpArray, element: &XmlElement) {
    for option in element.children_named("option") {
        options.insert(
            option.string("name"),
            convert_xml_element_value(option.string("value")),
        );
    }
}

/// `addIndex()`.
fn add_index(metadata: &mut ClassMetadataInfo, xml_index: &XmlElement) {
    let mut options = PhpArray::new();
    if xml_index.attr("background").is_some() {
        options.insert("background", Value::Bool(flag(xml_index, "background")));
    }
    if let Some(name) = xml_index.attr("name") {
        options.insert("name", Value::from(name));
    }
    for key in ["sparse", "unique"] {
        if xml_index.attr(key).is_some() {
            options.insert(key, Value::Bool(flag(xml_index, key)));
        }
    }
    add_options(&mut options, xml_index);

    if let Some(filter) = xml_index.child("partial-filter-expression") {
        let mut and = filter.children_named("and").peekable();
        let expression = if and.peek().is_some() {
            let expressions: Vec<Value> = and
                .map(|and| partial_filter_expression(&and))
                .filter(|expression| !expression.is_empty())
                .map(Value::Array)
                .collect();
            if expressions.is_empty() {
                PhpArray::new()
            } else {
                php_array! { "$and" => PhpArray::list(expressions) }
            }
        } else {
            partial_filter_expression(&filter)
        };
        if !expression.is_empty() {
            options.insert("partialFilterExpression", Value::Array(expression));
        }
    }
    metadata.add_index(&index_keys(xml_index), options);
}

/// `addSearchIndex()`.
fn add_search_index(
    metadata: &mut ClassMetadataInfo,
    search_index: &XmlElement,
) -> Result<(), Thrown> {
    let invalid = |message: String| Thrown::new("InvalidArgumentException", message, 0);
    let mut definition = PhpArray::new();
    let mut mappings = PhpArray::new();
    if let Some(dynamic) = search_index.attr("dynamic") {
        mappings.insert("dynamic", convert_xml_element_value(dynamic));
    }
    let fields = search_index_fields(search_index);
    if !fields.is_empty() {
        mappings.insert("fields", Value::Array(fields));
    }
    if !mappings.is_empty() {
        definition.insert("mappings", Value::Array(mappings));
    }

    for key in ["analyzer", "searchAnalyzer", "storedSource"] {
        if let Some(value) = search_index.attr(key) {
            definition.insert(key, convert_xml_element_value(value));
        }
    }

    for stored_source in search_index.children_named("stored-source") {
        if definition
            .get(&Key::from("storedSource"))
            .is_some_and(|value| !value.is_null())
        {
            return Err(invalid(
                "Search index definition already has a \"storedSource\" option".to_owned(),
            ));
        }
        let kind = stored_source.string("type");
        if kind != "include" && kind != "exclude" {
            return Err(invalid(format!(
                "Type \"{kind}\" is unsupported for <stored-source>"
            )));
        }
        let fields = stored_source
            .children_named("field")
            .map(|field| Value::from(field.string("name")));
        definition.insert(
            "storedSource",
            Value::Array(php_array! { kind => PhpArray::list(fields) }),
        );
    }

    let synonyms: Vec<Value> = search_index
        .children_named("synonym")
        .map(|synonym| {
            Value::Array(php_array! {
                "analyzer" => synonym.string("analyzer"),
                "name" => synonym.string("name"),
                "source" => php_array! { "collection" => synonym.string("sourceCollection") },
            })
        })
        .collect();
    if !synonyms.is_empty() {
        definition.insert("synonyms", Value::Array(PhpArray::list(synonyms)));
    }
    metadata.add_search_index(definition, search_index.attr("name"), "search")
}

/// The definitions of the `<field>` elements by name.
///
/// If a field is indexed with multiple data types, its definitions are in
/// a list. See:
/// <https://www.mongodb.com/docs/atlas/atlas-search/define-field-mappings/#index-field-as-multiple-data-types>
fn search_index_fields(element: &XmlElement) -> PhpArray {
    let mut fields = PhpArray::new();
    for field in element.children_named("field") {
        let name = field.string("name");
        let definition = Value::Array(search_index_field_definition(&field));
        let definition = match fields.get(&Key::from(name)) {
            Some(Value::Array(known)) => {
                let mut all: Vec<Value> = if known.is_list() {
                    known.values().cloned().collect()
                } else {
                    vec![Value::Array(known.clone())]
                };
                all.push(definition);
                Value::Array(PhpArray::list(all))
            }
            _ => definition,
        };
        fields.insert(name, definition);
    }
    fields
}

/// `getSearchIndexFieldDefinition()`.
///
/// PHP never ends for a `<field>` in a `<field>`: it makes the definition
/// of the outer field again. This gives the definition of the inner field.
fn search_index_field_definition(field: &XmlElement) -> PhpArray {
    let mut definition = PhpArray::new();
    let fields = search_index_fields(field);
    if !fields.is_empty() {
        definition.insert("fields", Value::Array(fields));
    }
    let multi: PhpArray = field
        .children_named("multi")
        .map(|multi| {
            (
                Key::from(multi.string("name")),
                Value::Array(search_index_field_definition(&multi)),
            )
        })
        .collect();
    if !multi.is_empty() {
        definition.insert("multi", Value::Array(multi));
    }
    for key in SEARCH_INDEX_FIELD_OPTIONS {
        if let Some(value) = field.attr(key) {
            definition.insert(key, convert_xml_element_value(value));
        }
    }
    definition
}

/// `addVectorSearchIndex()`.
fn add_vector_search_index(
    metadata: &mut ClassMetadataInfo,
    search_index: &XmlElement,
) -> Result<(), Thrown> {
    let mut fields: Vec<Value> = Vec::new();
    for vector_field in search_index.children_named("vector-field") {
        let mut field = php_array! {
            "type" => "vector",
            "path" => vector_field.string("path"),
            "numDimensions" => int(vector_field.string("numDimensions")),
            "similarity" => vector_field.string("similarity"),
        };
        if let Some(quantization) = vector_field.attr("quantization") {
            field.insert("quantization", Value::from(quantization));
        }
        let mut options = PhpArray::new();
        for (attribute, key) in [
            ("hnswMaxEdges", "maxEdges"),
            ("hnswNumEdgeCandidates", "numEdgeCandidates"),
        ] {
            if let Some(value) = vector_field.attr(attribute) {
                options.insert(key, Value::Int(int(value)));
            }
        }
        if !options.is_empty() {
            field.insert("hnswOptions", Value::Array(options));
        }
        fields.push(Value::Array(field));
    }
    for auto_embed_field in search_index.children_named("auto-embed-field") {
        fields.push(Value::Array(php_array! {
            "type" => "autoEmbed",
            "path" => auto_embed_field.string("path"),
            "modality" => auto_embed_field.string("modality"),
            "model" => auto_embed_field.string("model"),
        }));
    }
    for filter_field in search_index.children_named("filter-field") {
        fields.push(Value::Array(php_array! {
            "type" => "filter",
            "path" => filter_field.string("path"),
        }));
    }
    metadata.add_search_index(
        php_array! { "fields" => PhpArray::list(fields) },
        search_index.attr("name"),
        "vectorSearch",
    )
}

/// `getPartialFilterExpression()`, for the `<field>` elements of an
/// element.
fn partial_filter_expression(element: &XmlElement) -> PhpArray {
    let mut expression = PhpArray::new();
    for field in element.children_named("field") {
        let value = if let Some(value) = field.attr("value") {
            convert_xml_element_value(value)
        } else {
            let nested = partial_filter_expression(&field);
            if nested.is_empty() {
                continue;
            }
            Value::Array(nested)
        };
        let operator = field.string("operator");
        expression.insert(
            field.string("name"),
            if operator.is_empty() || operator == "0" {
                value
            } else {
                Value::Array(php_array! { format!("${operator}").as_str() => value })
            },
        );
    }
    expression
}

/// `convertXMLElementValue()`: converts XML strings to scalar values.
///
/// Special strings "false", "true", and "null" are converted to their
/// respective values. Numeric strings are cast to int or float depending
/// on whether they contain decimal separators or not.
fn convert_xml_element_value(value: &str) -> Value {
    let value = value.trim_matches([' ', '\n', '\r', '\t', '\u{b}', '\0']);
    match value {
        "true" => return Value::Bool(true),
        "false" => return Value::Bool(false),
        "null" => return Value::Null,
        _ => {}
    }
    if !numeric::is_numeric(value.as_bytes()) {
        return Value::from(value);
    }
    let digits = value.strip_prefix('-').unwrap_or(value);
    if digits.bytes().all(|byte| byte.is_ascii_digit()) {
        Value::Int(int(value))
    } else {
        Value::Float(ops::to_float(&Value::from(value)))
    }
}

/// `setShardKey()`.
fn set_shard_key(
    metadata: &mut ClassMetadataInfo,
    xml_shard_key: &XmlElement,
) -> Result<(), Thrown> {
    let mut options = PhpArray::new();
    if xml_shard_key.attr("unique").is_some() {
        options.insert("unique", Value::Bool(flag(xml_shard_key, "unique")));
    }
    if let Some(chunks) = xml_shard_key.attr("numInitialChunks") {
        options.insert("numInitialChunks", Value::Int(int(chunks)));
    }
    add_options(&mut options, xml_shard_key);
    metadata.set_shard_key(&index_keys(xml_shard_key), options)
}

/// `setReadPreference(...$this->transformReadPreference())`.
fn set_read_preference(metadata: &mut ClassMetadataInfo, read_preference: &XmlElement) {
    let tag_sets = read_preference.children_named("tag-set").map(|tag_set| {
        let tags: PhpArray = tag_set
            .children_named("tag")
            .map(|tag| {
                (
                    Key::from(tag.string("name")),
                    Value::from(tag.string("value")),
                )
            })
            .collect();
        Value::Array(tags)
    });
    let tags = PhpArray::list(tag_sets);
    metadata.set_read_preference(Some(read_preference.string("mode")), tags);
}

/// `new TimeSeries(...)` of `<time-series>`.
fn time_series_options(element: &XmlElement) -> Result<TimeSeries, Thrown> {
    let granularity = element.attr("granularity");
    if let Some(value) = granularity
        && !["seconds", "minutes", "hours"].contains(&value)
    {
        return Err(invalid_case(
            value,
            "Doctrine\\ODM\\MongoDB\\Mapping\\TimeSeries\\Granularity",
        ));
    }
    let seconds = |name: &str| element.attr(name).map(int);
    Ok(TimeSeries {
        time_field: element.string("time-field").to_owned(),
        meta_field: element.attr("meta-field").map(str::to_owned),
        granularity: granularity.map(str::to_owned),
        expire_after_seconds: seconds("expire-after-seconds"),
        bucket_max_span_seconds: seconds("bucket-max-span-seconds"),
        bucket_rounding_seconds: seconds("bucket-rounding-seconds"),
    })
}

/// What `Enum::from($value)` throws.
fn invalid_case(value: &str, enumeration: &str) -> Thrown {
    Thrown::new(
        "ValueError",
        format!("\"{value}\" is not a valid backing value for enum {enumeration}"),
        0,
    )
}

/// `addGridFSMappings()`.
fn add_grid_fs_mappings(
    metadata: &mut ClassMetadataInfo,
    xml_root: &XmlElement,
) -> Result<(), Thrown> {
    if !metadata.is_file {
        return Ok(());
    }
    for (element, name, kind) in DEFAULT_GRIDFS_MAPPINGS {
        let Some(element) = xml_root.child(element) else {
            continue;
        };
        let mut mapping = php_array! { "name" => name, "type" => kind, "notSaved" => true };
        if let Some(name) = element.attr("field-name") {
            mapping.insert("fieldName", Value::from(name));
        }
        add_field_mapping(metadata, mapping)?;
    }
    if let Some(file_metadata) = xml_root.child("metadata") {
        add_embed_mapping(metadata, &file_metadata, "metadata", "one")?;
    }
    Ok(())
}

/// `addEncryptionMapping()`.
fn encryption_mapping(encrypt: &XmlElement) -> Result<PhpArray, Thrown> {
    let mut mapping = PhpArray::new();
    for (key, value) in encrypt.attributes() {
        let value = match key {
            "queryType" => match value {
                "equality" => EncryptQuery::Equality.value(),
                "range" => EncryptQuery::Range.value(),
                other => return Err(invalid_case(other, EncryptQuery::CLASS)),
            },
            "min" | "max" => Value::from(value),
            "sparsity" | "precision" | "trimFactor" | "contention" => Value::Int(int(value)),
            other => {
                return Err(Thrown::new(
                    "UnhandledMatchError",
                    format!("Unhandled match case '{other}'"),
                    0,
                ));
            }
        };
        mapping.insert(key, value);
    }
    Ok(mapping)
}

/// `validateSchema()`: the document against `doctrine-mongo-mapping.xsd`.
fn validate_schema(file: &str, root: Option<&XmlElement>) -> Result<(), Thrown> {
    static SCHEMA: OnceLock<Result<Schema, String>> = OnceLock::new();
    let schema = SCHEMA
        .get_or_init(|| {
            Schema::parse(MAPPING_XSD, &mut |_| None).map_err(|error| format!("{error:?}"))
        })
        .as_ref()
        .map_err(|error| Thrown::new("LogicException", error.clone(), 0))?;
    let Some(root) = root else {
        return Err(mapping_exception::xml_mapping_file_invalid(file, ""));
    };
    let validation = schema
        .validate(root.document(), Some(file))
        .map_err(|refusal| Thrown::new("LogicException", format!("{refusal:?}"), 0))?;
    if validation.valid {
        return Ok(());
    }
    let errors: Vec<String> = validation
        .errors
        .iter()
        .map(|error| format!("Line {}:{}: {}", error.line, error.column, error.message))
        .collect();
    Err(mapping_exception::xml_mapping_file_invalid(
        file,
        &errors.join("\n"),
    ))
}

impl FileDriverImpl for XmlDriver {
    type Element = XmlElement;

    /// `loadMappingFile()`.
    fn load_mapping_file(&self, file: &str) -> Result<Vec<(String, XmlElement)>, Thrown> {
        let source = fs::read(file).map_err(|error| {
            Thrown::new(
                "ErrorException",
                format!("DOMDocument::load(): I/O warning : failed to load \"{file}\": {error}"),
                0,
            )
        })?;
        let xml_element = XmlElement::load(&source);
        validate_schema(file, xml_element.as_ref())?;
        let mut result: Vec<(String, XmlElement)> = Vec::new();
        for kind in DOCUMENT_ELEMENTS {
            for element in xml_element
                .iter()
                .flat_map(|root| root.children_named(kind))
            {
                let name = element.string("name").to_owned();
                match result.iter_mut().find(|(known, _)| *known == name) {
                    Some(entry) => entry.1 = element,
                    None => result.push((name, element)),
                }
            }
        }
        Ok(result)
    }

    fn load_metadata_for_class(
        &self,
        driver: &FileDriver<Self>,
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
        Self::load(driver, class_name, &mut metadata.write())
    }
}

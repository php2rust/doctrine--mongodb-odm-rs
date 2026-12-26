//! The mapping attributes (`Doctrine\ODM\MongoDB\Mapping\Attribute\*`)
//! and the registry that stands in for PHP's attribute syntax.
//!
//! PHP reads `#[ODM\Field(type: 'string')]` from the source; here a
//! class's attributes are declared once with [`register_attributes`],
//! next to its `php_reflection::register_class` declaration, as
//! php2rust/doctrine--orm-rs does for the ORM's attributes:
//!
//! ```
//! use php2rs_doctrine_mongodb_odm::mapping::attributes::{
//!     self, ClassAttributes, Document, Field, Id,
//! };
//!
//! attributes::register_attributes(
//!     ClassAttributes::new("App\\Document\\User")
//!         .class(Document::default())
//!         .property("id", [Id::default().into()])
//!         .property("name", [Field::typed("string").into()]),
//! );
//! ```
//!
//! Each attribute is a struct with the public properties of its PHP class
//! and that class's constructor defaults as `Default`. A field attribute's
//! [`FieldAttribute::to_array`] is `(array) $attribute`: its public
//! properties in declaration order (the parent's first), `null`s
//! included, which the driver merges into the field mapping.
//!
//! Upstream: doctrine/mongodb-odm src/Mapping/Attribute/MappingAttribute.php src/Mapping/Attribute/AbstractDocument.php src/Mapping/Attribute/Document.php src/Mapping/Attribute/MappedSuperclass.php src/Mapping/Attribute/EmbeddedDocument.php src/Mapping/Attribute/QueryResultDocument.php src/Mapping/Attribute/AbstractField.php src/Mapping/Attribute/Field.php src/Mapping/Attribute/Id.php src/Mapping/Attribute/EmbedOne.php src/Mapping/Attribute/EmbedMany.php src/Mapping/Attribute/ReferenceOne.php src/Mapping/Attribute/ReferenceMany.php src/Mapping/Attribute/AbstractIndex.php src/Mapping/Attribute/Index.php src/Mapping/Attribute/UniqueIndex.php src/Mapping/Attribute/AlsoLoad.php src/Mapping/Attribute/Version.php src/Mapping/Attribute/Lock.php src/Mapping/Attribute/InheritanceType.php src/Mapping/Attribute/DiscriminatorField.php src/Mapping/Attribute/DiscriminatorMap.php src/Mapping/Attribute/DiscriminatorValue.php src/Mapping/Attribute/DefaultDiscriminatorValue.php src/Mapping/Attribute/ChangeTrackingPolicy.php src/Mapping/Attribute/ReadPreference.php src/Mapping/Attribute/HasLifecycleCallbacks.php src/Mapping/Attribute/PrePersist.php src/Mapping/Attribute/PostPersist.php src/Mapping/Attribute/PreUpdate.php src/Mapping/Attribute/PostUpdate.php src/Mapping/Attribute/PreRemove.php src/Mapping/Attribute/PostRemove.php src/Mapping/Attribute/PreLoad.php src/Mapping/Attribute/PostLoad.php src/Mapping/Attribute/PreFlush.php src/Mapping/Attribute/File.php src/Mapping/Attribute/View.php src/Mapping/Attribute/Encrypt.php src/Mapping/EncryptQuery.php src/Mapping/Attribute/SearchIndex.php src/Mapping/Attribute/VectorSearchIndex.php src/Mapping/Attribute/ShardKey.php src/Mapping/Attribute/TimeSeries.php src/Mapping/TimeSeries/Granularity.php src/Mapping/Attribute/Validation.php src/Mapping/Attribute/File/ChunkSize.php src/Mapping/Attribute/File/Filename.php src/Mapping/Attribute/File/Length.php src/Mapping/Attribute/File/Metadata.php src/Mapping/Attribute/File/UploadDate.php

#![expect(
    clippy::disallowed_types,
    reason = "a class's declared attributes are shared by the registry and every reader, as PHP's reflection data is"
)]

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock};

use php2rs_compatibility_tools::value::object::EnumCase;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::UtcDateTime;

pub use crate::mapping::class_metadata::TimeSeries;
use crate::poison::IgnorePoison;

/// `ClassMetadata::ONE`.
pub const ONE: &str = "one";
/// `ClassMetadata::MANY`.
pub const MANY: &str = "many";
/// `CollectionHelper::DEFAULT_STRATEGY` (`pushAll`).
pub const DEFAULT_STRATEGY: &str = "pushAll";
/// `ClassMetadata::REFERENCE_STORE_AS_DB_REF`.
pub const REFERENCE_STORE_AS_DB_REF: &str = "dbRef";

fn opt_string(value: Option<&String>) -> Value {
    value.map_or(Value::Null, |s| Value::from(s.as_str()))
}

fn opt_array(value: Option<&PhpArray>) -> Value {
    value.map_or(Value::Null, |a| Value::Array(a.clone()))
}

fn opt_int(value: Option<i64>) -> Value {
    value.map_or(Value::Null, Value::Int)
}

fn opt_bool(value: Option<bool>) -> Value {
    value.map_or(Value::Null, Value::Bool)
}

/// The properties of `AbstractField`, shared by the field attributes.
#[derive(Debug, Clone, PartialEq, Default)]
#[expect(clippy::struct_excessive_bools, reason = "the attribute's arguments")]
pub struct AbstractField {
    /// `$name`: the field's name in the database.
    pub name: Option<String>,
    /// `$type`.
    pub r#type: Option<String>,
    /// `$nullable`.
    pub nullable: bool,
    /// `$options`.
    pub options: PhpArray,
    /// `$strategy`.
    pub strategy: Option<String>,
    /// `$notSaved`.
    pub not_saved: bool,
}

impl AbstractField {
    fn write(&self, array: &mut PhpArray) {
        array.insert("name", opt_string(self.name.as_ref()));
        array.insert("type", opt_string(self.r#type.as_ref()));
        array.insert("nullable", Value::Bool(self.nullable));
        array.insert("options", Value::Array(self.options.clone()));
        array.insert("strategy", opt_string(self.strategy.as_ref()));
        array.insert("notSaved", Value::Bool(self.not_saved));
    }
}

/// `#[Field]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Field {
    /// The `AbstractField` properties.
    pub field: AbstractField,
    /// `$enumType`.
    pub enum_type: Option<String>,
}

impl Field {
    /// `#[Field(type: $type)]`.
    pub fn typed(type_name: &str) -> Self {
        Self {
            field: AbstractField {
                r#type: Some(type_name.to_owned()),
                ..AbstractField::default()
            },
            enum_type: None,
        }
    }
}

/// `#[Id]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Id {
    /// The `AbstractField` properties (`$strategy` defaults to `auto`).
    pub field: AbstractField,
}

impl Default for Id {
    fn default() -> Self {
        Self {
            field: AbstractField {
                strategy: Some("auto".to_owned()),
                ..AbstractField::default()
            },
        }
    }
}

impl Id {
    /// `#[Id(strategy: $strategy)]`.
    pub fn strategy(strategy: &str) -> Self {
        Self {
            field: AbstractField {
                strategy: Some(strategy.to_owned()),
                ..AbstractField::default()
            },
        }
    }
}

/// The properties of `EmbedOne` and `EmbedMany` (`$type` is `one` or
/// `many`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Embedded {
    /// The `AbstractField` properties.
    pub field: AbstractField,
    /// `$targetDocument`.
    pub target_document: Option<String>,
    /// `$discriminatorField`.
    pub discriminator_field: Option<String>,
    /// `$discriminatorMap`.
    pub discriminator_map: Option<PhpArray>,
    /// `$defaultDiscriminatorValue`.
    pub default_discriminator_value: Option<String>,
}

/// `#[EmbedOne]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EmbedOne(pub Embedded);

impl EmbedOne {
    /// `#[EmbedOne(targetDocument: $target)]`.
    pub fn target(target_document: &str) -> Self {
        Self(Embedded {
            target_document: Some(target_document.to_owned()),
            ..Embedded::default()
        })
    }
}

/// `#[EmbedMany]`.
#[derive(Debug, Clone, PartialEq)]
pub struct EmbedMany {
    /// The `EmbedOne`-like properties (`$strategy` defaults to `pushAll`).
    pub embedded: Embedded,
    /// `$collectionClass`.
    pub collection_class: Option<String>,
    /// `$storeEmptyArray`.
    pub store_empty_array: bool,
}

impl Default for EmbedMany {
    fn default() -> Self {
        Self {
            embedded: Embedded {
                field: AbstractField {
                    strategy: Some(DEFAULT_STRATEGY.to_owned()),
                    ..AbstractField::default()
                },
                ..Embedded::default()
            },
            collection_class: None,
            store_empty_array: false,
        }
    }
}

impl EmbedMany {
    /// `#[EmbedMany(targetDocument: $target)]`.
    pub fn target(target_document: &str) -> Self {
        let mut attribute = Self::default();
        attribute.embedded.target_document = Some(target_document.to_owned());
        attribute
    }
}

/// The properties of `ReferenceOne` and `ReferenceMany`.
#[derive(Debug, Clone, PartialEq)]
pub struct Reference {
    /// The `AbstractField` properties.
    pub field: AbstractField,
    /// `$storeAs` (`dbRef` by default).
    pub store_as: String,
    /// `$targetDocument`.
    pub target_document: Option<String>,
    /// `$discriminatorField`.
    pub discriminator_field: Option<String>,
    /// `$discriminatorMap`.
    pub discriminator_map: Option<PhpArray>,
    /// `$defaultDiscriminatorValue`.
    pub default_discriminator_value: Option<String>,
    /// `$orphanRemoval`.
    pub orphan_removal: Option<bool>,
    /// `$inversedBy`.
    pub inversed_by: Option<String>,
    /// `$mappedBy`.
    pub mapped_by: Option<String>,
    /// `$repositoryMethod`.
    pub repository_method: Option<String>,
    /// `$sort`.
    pub sort: PhpArray,
    /// `$criteria`.
    pub criteria: PhpArray,
    /// `$limit`.
    pub limit: Option<i64>,
    /// `$skip`.
    pub skip: Option<i64>,
    /// `$cascade`: a string (`'all'`, `'persist'`) or a list of them.
    pub cascade: Value,
}

impl Default for Reference {
    fn default() -> Self {
        Self {
            field: AbstractField::default(),
            store_as: REFERENCE_STORE_AS_DB_REF.to_owned(),
            target_document: None,
            discriminator_field: None,
            discriminator_map: None,
            default_discriminator_value: None,
            orphan_removal: None,
            inversed_by: None,
            mapped_by: None,
            repository_method: None,
            sort: PhpArray::new(),
            criteria: PhpArray::new(),
            limit: None,
            skip: None,
            cascade: Value::Null,
        }
    }
}

impl Reference {
    fn write(&self, array: &mut PhpArray) {
        array.insert("storeAs", Value::from(self.store_as.as_str()));
        array.insert("targetDocument", opt_string(self.target_document.as_ref()));
        array.insert(
            "discriminatorField",
            opt_string(self.discriminator_field.as_ref()),
        );
        array.insert(
            "discriminatorMap",
            opt_array(self.discriminator_map.as_ref()),
        );
        array.insert(
            "defaultDiscriminatorValue",
            opt_string(self.default_discriminator_value.as_ref()),
        );
        array.insert("orphanRemoval", opt_bool(self.orphan_removal));
        array.insert("inversedBy", opt_string(self.inversed_by.as_ref()));
        array.insert("mappedBy", opt_string(self.mapped_by.as_ref()));
        array.insert(
            "repositoryMethod",
            opt_string(self.repository_method.as_ref()),
        );
        array.insert("sort", Value::Array(self.sort.clone()));
        array.insert("criteria", Value::Array(self.criteria.clone()));
        array.insert("limit", opt_int(self.limit));
        array.insert("skip", opt_int(self.skip));
    }
}

/// `#[ReferenceOne]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReferenceOne(pub Reference);

impl ReferenceOne {
    /// `#[ReferenceOne(targetDocument: $target)]`.
    pub fn target(target_document: &str) -> Self {
        Self(Reference {
            target_document: Some(target_document.to_owned()),
            ..Reference::default()
        })
    }
}

/// `#[ReferenceMany]`.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceMany {
    /// The `ReferenceOne`-like properties (`$strategy` defaults to
    /// `pushAll`).
    pub reference: Reference,
    /// `$collectionClass`.
    pub collection_class: Option<String>,
    /// `$prime`.
    pub prime: PhpArray,
    /// `$storeEmptyArray`.
    pub store_empty_array: bool,
}

impl Default for ReferenceMany {
    fn default() -> Self {
        Self {
            reference: Reference {
                field: AbstractField {
                    strategy: Some(DEFAULT_STRATEGY.to_owned()),
                    ..AbstractField::default()
                },
                ..Reference::default()
            },
            collection_class: None,
            prime: PhpArray::new(),
            store_empty_array: false,
        }
    }
}

impl ReferenceMany {
    /// `#[ReferenceMany(targetDocument: $target)]`.
    pub fn target(target_document: &str) -> Self {
        let mut attribute = Self::default();
        attribute.reference.target_document = Some(target_document.to_owned());
        attribute
    }
}

/// `#[File\ChunkSize]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChunkSize;

/// `#[File\Filename]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Filename;

/// `#[File\Length]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Length;

/// `#[File\UploadDate]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UploadDate;

/// `#[File\Metadata]`: an embedded document in the field `metadata`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Metadata(pub Embedded);

impl Metadata {
    /// `#[File\Metadata(targetDocument: $target)]`.
    pub fn target(target_document: &str) -> Self {
        Self(EmbedOne::target(target_document).0)
    }
}

/// A field of a `GridFS` file that the server writes.
fn file_field(name: &str, type_name: &str) -> AbstractField {
    AbstractField {
        name: Some(name.to_owned()),
        r#type: Some(type_name.to_owned()),
        not_saved: true,
        ..AbstractField::default()
    }
}

/// A field attribute (`AbstractField` subclass).
#[derive(Debug, Clone, PartialEq)]
pub enum FieldAttribute {
    /// `#[Field]`.
    Field(Field),
    /// `#[Id]`.
    Id(Id),
    /// `#[EmbedOne]`.
    EmbedOne(EmbedOne),
    /// `#[EmbedMany]`.
    EmbedMany(EmbedMany),
    /// `#[ReferenceOne]`.
    ReferenceOne(ReferenceOne),
    /// `#[ReferenceMany]`.
    ReferenceMany(ReferenceMany),
    /// `#[File\ChunkSize]`.
    ChunkSize(ChunkSize),
    /// `#[File\Filename]`.
    Filename(Filename),
    /// `#[File\Length]`.
    Length(Length),
    /// `#[File\UploadDate]`.
    UploadDate(UploadDate),
    /// `#[File\Metadata]`.
    Metadata(Metadata),
}

impl FieldAttribute {
    /// `(array) $attribute`: the public properties in PHP's declaration
    /// order.
    pub fn to_array(&self) -> PhpArray {
        let mut array = PhpArray::new();
        match self {
            Self::Field(field) => {
                field.field.write(&mut array);
                array.insert("enumType", opt_string(field.enum_type.as_ref()));
            }
            Self::Id(id) => {
                id.field.write(&mut array);
                array.insert("id", Value::Bool(true));
            }
            Self::EmbedOne(EmbedOne(embedded)) => {
                let mut field = embedded.field.clone();
                field.r#type = Some(ONE.to_owned());
                field.write(&mut array);
                write_embedded(embedded, &mut array);
            }
            Self::EmbedMany(many) => {
                let mut field = many.embedded.field.clone();
                field.r#type = Some(MANY.to_owned());
                field.write(&mut array);
                write_embedded(&many.embedded, &mut array);
                array.insert(
                    "collectionClass",
                    opt_string(many.collection_class.as_ref()),
                );
                array.insert("storeEmptyArray", Value::Bool(many.store_empty_array));
            }
            Self::ReferenceOne(ReferenceOne(reference)) => {
                let mut field = reference.field.clone();
                field.r#type = Some(ONE.to_owned());
                field.write(&mut array);
                array.insert("reference", Value::Bool(true));
                reference.write(&mut array);
                array.insert("cascade", reference.cascade.clone());
            }
            Self::ReferenceMany(many) => {
                let mut field = many.reference.field.clone();
                field.r#type = Some(MANY.to_owned());
                field.write(&mut array);
                array.insert("reference", Value::Bool(true));
                many.reference.write(&mut array);
                array.insert(
                    "collectionClass",
                    opt_string(many.collection_class.as_ref()),
                );
                array.insert("prime", Value::Array(many.prime.clone()));
                array.insert("storeEmptyArray", Value::Bool(many.store_empty_array));
                array.insert("cascade", many.reference.cascade.clone());
            }
            Self::ChunkSize(_) => file_field("chunkSize", "int").write(&mut array),
            Self::Filename(_) => file_field("filename", "string").write(&mut array),
            Self::Length(_) => file_field("length", "int").write(&mut array),
            Self::UploadDate(_) => file_field("uploadDate", "date").write(&mut array),
            Self::Metadata(Metadata(embedded)) => {
                let mut field = embedded.field.clone();
                field.name = Some("metadata".to_owned());
                field.r#type = Some(ONE.to_owned());
                field.write(&mut array);
                write_embedded(embedded, &mut array);
            }
        }
        array
    }
}

fn write_embedded(embedded: &Embedded, array: &mut PhpArray) {
    array.insert("embedded", Value::Bool(true));
    array.insert(
        "targetDocument",
        opt_string(embedded.target_document.as_ref()),
    );
    array.insert(
        "discriminatorField",
        opt_string(embedded.discriminator_field.as_ref()),
    );
    array.insert(
        "discriminatorMap",
        opt_array(embedded.discriminator_map.as_ref()),
    );
    array.insert(
        "defaultDiscriminatorValue",
        opt_string(embedded.default_discriminator_value.as_ref()),
    );
}

/// `#[Document]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Document {
    /// `$db`.
    pub db: Option<String>,
    /// `$collection`: a name, or `['name' => ..., 'capped' => ...]`.
    pub collection: Value,
    /// `$repositoryClass`.
    pub repository_class: Option<String>,
    /// `$indexes` (deprecated upstream).
    pub indexes: Vec<Index>,
    /// `$readOnly`.
    pub read_only: bool,
    /// `$shardKey`.
    pub shard_key: Option<String>,
    /// `$writeConcern`.
    pub write_concern: Value,
}

impl Document {
    /// `#[Document(collection: $name)]`.
    pub fn collection(name: &str) -> Self {
        Self {
            collection: Value::from(name),
            ..Self::default()
        }
    }
}

/// `#[File]`: a `GridFS` file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct File {
    /// `$db`.
    pub db: Option<String>,
    /// `$bucketName`.
    pub bucket_name: Option<String>,
    /// `$repositoryClass`.
    pub repository_class: Option<String>,
    /// `$indexes` (deprecated upstream).
    pub indexes: Vec<Index>,
    /// `$readOnly`.
    pub read_only: bool,
    /// `$shardKey`.
    pub shard_key: Option<String>,
    /// `$writeConcern`.
    pub write_concern: Value,
    /// `$chunkSizeBytes`.
    pub chunk_size_bytes: Option<i64>,
}

/// `#[View]`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[expect(
    clippy::struct_field_names,
    reason = "upstream's name of the parameter"
)]
pub struct View {
    /// `$db`.
    pub db: Option<String>,
    /// `$view`: the name of the view.
    pub view: Option<String>,
    /// `$rootClass`: the document that the view reads.
    pub root_class: Option<String>,
    /// `$repositoryClass`.
    pub repository_class: Option<String>,
}

/// `#[MappedSuperclass]`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MappedSuperclass {
    /// `$repositoryClass`.
    pub repository_class: Option<String>,
    /// `$collection`.
    pub collection: Option<String>,
}

/// `#[EmbeddedDocument]`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EmbeddedDocument;

/// `#[QueryResultDocument]`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueryResultDocument;

/// `#[Index]` and `#[UniqueIndex]` (`AbstractIndex`).
#[derive(Debug, Clone, PartialEq, Default)]
#[expect(clippy::struct_excessive_bools, reason = "the attribute's arguments")]
pub struct Index {
    /// `$keys`.
    pub keys: PhpArray,
    /// `$name`.
    pub name: Option<String>,
    /// `$background`.
    pub background: Option<bool>,
    /// `$expireAfterSeconds`.
    pub expire_after_seconds: Option<i64>,
    /// `$order`.
    pub order: Value,
    /// `$unique`.
    pub unique: bool,
    /// `$sparse`.
    pub sparse: bool,
    /// `$options`.
    pub options: PhpArray,
    /// `$partialFilterExpression`.
    pub partial_filter_expression: PhpArray,
}

impl Index {
    /// `#[UniqueIndex]`.
    pub fn unique() -> Self {
        Self {
            unique: true,
            ..Self::default()
        }
    }
}

/// `#[SearchIndex]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchIndex {
    /// `$name`.
    pub name: Option<String>,
    /// `$dynamic`.
    pub dynamic: Option<bool>,
    /// `$fields`.
    pub fields: Option<PhpArray>,
    /// `$analyzer`.
    pub analyzer: Option<String>,
    /// `$searchAnalyzer`.
    pub search_analyzer: Option<String>,
    /// `$analyzers`.
    pub analyzers: Option<PhpArray>,
    /// `$storedSource`: a boolean or an array.
    pub stored_source: Value,
    /// `$synonyms`.
    pub synonyms: Option<PhpArray>,
}

/// `#[VectorSearchIndex]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VectorSearchIndex {
    /// `$fields`.
    pub fields: PhpArray,
    /// `$name`.
    pub name: Option<String>,
}

/// `#[ShardKey]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShardKey {
    /// `$keys`.
    pub keys: PhpArray,
    /// `$unique`.
    pub unique: Option<bool>,
    /// `$numInitialChunks`.
    pub num_initial_chunks: Option<i64>,
}

/// `#[Validation]`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Validation {
    /// `$validator`: the expression as extended JSON.
    pub validator: Option<String>,
    /// `$action`.
    pub action: Option<String>,
    /// `$level`.
    pub level: Option<String>,
}

/// `Mapping\EncryptQuery`: the queries that an encrypted field supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptQuery {
    /// `EncryptQuery::Equality`.
    Equality,
    /// `EncryptQuery::Range`.
    Range,
}

impl EncryptQuery {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Mapping\\EncryptQuery";

    /// The case as a PHP value.
    pub fn value(self) -> Value {
        let (name, value) = match self {
            Self::Equality => ("Equality", "equality"),
            Self::Range => ("Range", "range"),
        };
        Value::Object(EnumCase::new(Self::CLASS, name, Some(Value::from(value))).object())
    }
}

/// `#[Encrypt]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Encrypt {
    /// `$queryType`.
    pub query_type: Option<EncryptQuery>,
    /// `$min`: a number, a `UTCDateTime`, or a date, which becomes one.
    pub min: Value,
    /// `$max`: as `$min`.
    pub max: Value,
    /// `$sparsity`.
    pub sparsity: Option<i64>,
    /// `$precision`.
    pub precision: Option<i64>,
    /// `$trimFactor`.
    pub trim_factor: Option<i64>,
    /// `$contention`.
    pub contention: Option<i64>,
}

/// `$date instanceof DateTimeInterface ? new UTCDateTime($date) : $date`.
fn utc_date_time(value: &Value) -> Result<Value, Thrown> {
    if value
        .as_object()
        .is_some_and(|object| object.instance_of("DateTimeInterface"))
    {
        return UtcDateTime::new(value).map(UtcDateTime::object);
    }
    Ok(value.clone())
}

impl Encrypt {
    /// `(array) $attribute`: the public properties in PHP's declaration
    /// order.
    pub fn to_array(&self) -> Result<PhpArray, Thrown> {
        Ok(php_array! {
            "min" => utc_date_time(&self.min)?,
            "max" => utc_date_time(&self.max)?,
            "queryType" => self.query_type.map_or(Value::Null, EncryptQuery::value),
            "sparsity" => opt_int(self.sparsity),
            "precision" => opt_int(self.precision),
            "trimFactor" => opt_int(self.trim_factor),
            "contention" => opt_int(self.contention),
        })
    }
}

/// `#[AlsoLoad($value, $name)]`.
#[derive(Debug, Clone, PartialEq)]
pub struct AlsoLoad {
    /// `$value`: a field name or a list of them.
    pub value: Value,
    /// `$name`.
    pub name: Option<String>,
}

/// A mapping attribute.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "attributes are declared once per class; boxing would only add noise"
)]
pub enum MappingAttribute {
    /// `#[Document]`.
    Document(Document),
    /// `#[File]`.
    File(File),
    /// `#[View]`.
    View(View),
    /// `#[MappedSuperclass]`.
    MappedSuperclass(MappedSuperclass),
    /// `#[EmbeddedDocument]`.
    EmbeddedDocument(EmbeddedDocument),
    /// `#[QueryResultDocument]`.
    QueryResultDocument(QueryResultDocument),
    /// A field attribute.
    Field(FieldAttribute),
    /// `#[Index]` or `#[UniqueIndex]`.
    Index(Index),
    /// `#[Indexes]` (`Annotations\Indexes`, deprecated upstream).
    Indexes(Vec<Index>),
    /// `#[SearchIndex]`.
    SearchIndex(SearchIndex),
    /// `#[VectorSearchIndex]`.
    VectorSearchIndex(VectorSearchIndex),
    /// `#[ShardKey]`.
    ShardKey(ShardKey),
    /// `#[TimeSeries]`.
    TimeSeries(TimeSeries),
    /// `#[Validation]`.
    Validation(Validation),
    /// `#[Encrypt]`.
    Encrypt(Encrypt),
    /// `#[AlsoLoad]`.
    AlsoLoad(AlsoLoad),
    /// `#[Version]`.
    Version,
    /// `#[Lock]`.
    Lock,
    /// `#[InheritanceType($value)]`.
    InheritanceType(String),
    /// `#[DiscriminatorField($value)]`.
    DiscriminatorField(String),
    /// `#[DiscriminatorMap($value)]`.
    DiscriminatorMap(PhpArray),
    /// `#[DiscriminatorValue($value)]`.
    DiscriminatorValue(String),
    /// `#[DefaultDiscriminatorValue($value)]`.
    DefaultDiscriminatorValue(String),
    /// `#[ChangeTrackingPolicy($value)]`.
    ChangeTrackingPolicy(String),
    /// `#[ReadPreference($value, $tags)]`.
    ReadPreference(String, Option<PhpArray>),
    /// `#[HasLifecycleCallbacks]`.
    HasLifecycleCallbacks,
    /// A lifecycle callback attribute (`#[PrePersist]`, ...): the event
    /// name (`Events::prePersist`, ...).
    LifecycleCallback(&'static str),
}

impl MappingAttribute {
    /// The short class name of an `AbstractDocument` attribute, for
    /// `classCanOnlyBeMappedByOneAbstractDocument()`.
    pub const fn document_short_name(&self) -> Option<&'static str> {
        match self {
            Self::Document(_) => Some("Document"),
            Self::File(_) => Some("File"),
            Self::View(_) => Some("View"),
            Self::MappedSuperclass(_) => Some("MappedSuperclass"),
            Self::EmbeddedDocument(_) => Some("EmbeddedDocument"),
            Self::QueryResultDocument(_) => Some("QueryResultDocument"),
            _ => None,
        }
    }
}

macro_rules! from_attribute {
    ($($ty:ident => $variant:ident),* $(,)?) => {
        $(
            impl From<$ty> for MappingAttribute {
                fn from(value: $ty) -> Self {
                    Self::$variant(value)
                }
            }
        )*
    };
}

from_attribute!(
    Document => Document,
    File => File,
    View => View,
    SearchIndex => SearchIndex,
    VectorSearchIndex => VectorSearchIndex,
    ShardKey => ShardKey,
    TimeSeries => TimeSeries,
    Validation => Validation,
    Encrypt => Encrypt,
    MappedSuperclass => MappedSuperclass,
    EmbeddedDocument => EmbeddedDocument,
    QueryResultDocument => QueryResultDocument,
    FieldAttribute => Field,
    Index => Index,
    AlsoLoad => AlsoLoad,
);

macro_rules! from_field {
    ($($ty:ident),* $(,)?) => {
        $(
            impl From<$ty> for MappingAttribute {
                fn from(value: $ty) -> Self {
                    Self::Field(FieldAttribute::$ty(value))
                }
            }
        )*
    };
}

from_field!(
    Field,
    Id,
    EmbedOne,
    EmbedMany,
    ReferenceOne,
    ReferenceMany,
    ChunkSize,
    Filename,
    Length,
    UploadDate,
    Metadata,
);

/// The attributes of one class, its properties and its methods, in
/// declaration order.
#[derive(Debug, Clone, Default)]
pub struct ClassAttributes {
    name: String,
    class: Vec<MappingAttribute>,
    properties: Vec<(String, Vec<MappingAttribute>)>,
    methods: Vec<(String, Vec<MappingAttribute>)>,
}

impl ClassAttributes {
    /// The attributes of `class`, none yet.
    pub fn new(class: impl Into<String>) -> Self {
        Self {
            name: class.into(),
            ..Self::default()
        }
    }

    /// Adds a class attribute.
    #[must_use]
    pub fn class(mut self, attribute: impl Into<MappingAttribute>) -> Self {
        self.class.push(attribute.into());
        self
    }

    /// Adds attributes to a property.
    #[must_use]
    pub fn property(
        mut self,
        name: &str,
        attributes: impl IntoIterator<Item = MappingAttribute>,
    ) -> Self {
        let attributes = attributes.into_iter();
        match self.properties.iter_mut().find(|(known, _)| known == name) {
            Some((_, known)) => known.extend(attributes),
            None => self
                .properties
                .push((name.to_owned(), attributes.collect())),
        }
        self
    }

    /// Adds attributes to a method.
    #[must_use]
    pub fn method(
        mut self,
        name: &str,
        attributes: impl IntoIterator<Item = MappingAttribute>,
    ) -> Self {
        let attributes = attributes.into_iter();
        match self
            .methods
            .iter_mut()
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
        {
            Some((_, known)) => known.extend(attributes),
            None => self.methods.push((name.to_owned(), attributes.collect())),
        }
        self
    }

    /// The class name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

type Registry = HashMap<String, Arc<ClassAttributes>>;

static REGISTRY: LazyLock<RwLock<Registry>> = LazyLock::new(|| RwLock::new(HashMap::new()));

/// Declares a class's attributes, replacing any earlier declaration.
pub fn register_attributes(attributes: ClassAttributes) {
    REGISTRY
        .write()
        .ignore_poison()
        .insert(attributes.name.to_ascii_lowercase(), Arc::new(attributes));
}

fn attributes_of(class: &str) -> Option<Arc<ClassAttributes>> {
    REGISTRY
        .read()
        .ignore_poison()
        .get(&class.to_ascii_lowercase())
        .cloned()
}

/// `ReflectionClass::getAttributes()` of a mapped class.
pub fn class_attributes(class: &str) -> Vec<MappingAttribute> {
    attributes_of(class).map_or_else(Vec::new, |a| a.class.clone())
}

/// `ReflectionProperty::getAttributes()`, for the class that declares the
/// property.
pub fn property_attributes(class: &str, property: &str) -> Vec<MappingAttribute> {
    attributes_of(class)
        .and_then(|a| {
            a.properties
                .iter()
                .find(|(name, _)| name == property)
                .map(|(_, attributes)| attributes.clone())
        })
        .unwrap_or_default()
}

/// `ReflectionMethod::getAttributes()`, for the class that declares the
/// method; with the method names, in declaration order.
pub fn method_attributes(class: &str) -> Vec<(String, Vec<MappingAttribute>)> {
    attributes_of(class).map_or_else(Vec::new, |a| a.methods.clone())
}

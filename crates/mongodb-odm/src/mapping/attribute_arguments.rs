//! A mapping attribute from its PHP class name and its arguments, for code
//! that knows a mapping only as data (a mapping reader, a generated
//! declaration).
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops};

use crate::mapping::attributes::{
    AbstractField, AlsoLoad, ChunkSize, Document, EmbedMany, EmbedOne, Embedded, EmbeddedDocument,
    Encrypt, EncryptQuery, Field, FieldAttribute, File, Filename, Id, Index, Length,
    MappedSuperclass, MappingAttribute, Metadata, QueryResultDocument, Reference, ReferenceMany,
    ReferenceOne, SearchIndex, ShardKey, TimeSeries, UploadDate, Validation, VectorSearchIndex,
    View,
};
use crate::{event, util};

/// The two namespaces that hold the attributes.
const NAMESPACES: [&str; 2] = [
    "Doctrine\\ODM\\MongoDB\\Mapping\\Attribute\\",
    "Doctrine\\ODM\\MongoDB\\Mapping\\Annotations\\",
];

/// Named constructor arguments.
struct Named<'a>(&'a PhpArray);

impl Named<'_> {
    fn value(&self, name: &str) -> Option<&Value> {
        self.0
            .get(&Key::from(name))
            .filter(|value| !value.is_null())
    }

    fn any(&self, name: &str) -> Value {
        self.value(name).cloned().unwrap_or_default()
    }

    fn string(&self, name: &str) -> Option<String> {
        let value = match self.value(name)? {
            // A backed enumeration, such as `TimeSeries\Granularity`.
            Value::Object(object) => object.properties().get(&Key::from("value")).cloned()?,
            other => other.clone(),
        };
        util::lossy(&value).ok()
    }

    fn text(&self, name: &str) -> String {
        self.string(name).unwrap_or_default()
    }

    fn int(&self, name: &str) -> Option<i64> {
        self.value(name).map(ops::to_int)
    }

    fn bool(&self, name: &str) -> Option<bool> {
        self.value(name).map(Value::is_truthy)
    }

    fn flag(&self, name: &str) -> bool {
        self.bool(name).unwrap_or_default()
    }

    fn optional_array(&self, name: &str) -> Option<PhpArray> {
        match self.value(name) {
            Some(Value::Array(array)) => Some(array.clone()),
            _ => None,
        }
    }

    fn array(&self, name: &str) -> PhpArray {
        self.optional_array(name).unwrap_or_default()
    }

    /// The indexes of a list of `Index` attributes: each one is the array of
    /// its own named arguments.
    fn indexes(&self, name: &str) -> Vec<Index> {
        self.array(name)
            .values()
            .filter_map(|value| match value {
                Value::Array(array) => Some(Named(array).index(&Index::default())),
                _ => None,
            })
            .collect()
    }

    fn field(&self, default: AbstractField) -> AbstractField {
        AbstractField {
            name: self.string("name"),
            r#type: self.string("type"),
            nullable: self.flag("nullable"),
            options: self.array("options"),
            strategy: self.string("strategy").or(default.strategy),
            not_saved: self.flag("notSaved"),
        }
    }

    fn embedded(&self, default: AbstractField) -> Embedded {
        Embedded {
            field: self.field(default),
            target_document: self.string("targetDocument"),
            discriminator_field: self.string("discriminatorField"),
            discriminator_map: self.optional_array("discriminatorMap"),
            default_discriminator_value: self.string("defaultDiscriminatorValue"),
        }
    }

    fn reference(&self, default: Reference) -> Reference {
        Reference {
            field: self.field(default.field),
            store_as: self.string("storeAs").unwrap_or(default.store_as),
            target_document: self.string("targetDocument"),
            discriminator_field: self.string("discriminatorField"),
            discriminator_map: self.optional_array("discriminatorMap"),
            default_discriminator_value: self.string("defaultDiscriminatorValue"),
            orphan_removal: self.bool("orphanRemoval"),
            inversed_by: self.string("inversedBy"),
            mapped_by: self.string("mappedBy"),
            repository_method: self.string("repositoryMethod"),
            sort: self.array("sort"),
            criteria: self.array("criteria"),
            limit: self.int("limit"),
            skip: self.int("skip"),
            cascade: self.any("cascade"),
        }
    }

    fn index(&self, default: &Index) -> Index {
        Index {
            keys: self.array("keys"),
            name: self.string("name"),
            background: self.bool("background"),
            expire_after_seconds: self.int("expireAfterSeconds"),
            order: self.any("order"),
            unique: self.bool("unique").unwrap_or(default.unique),
            sparse: self.flag("sparse"),
            options: self.array("options"),
            partial_filter_expression: self.array("partialFilterExpression"),
        }
    }

    fn encrypt(&self) -> Encrypt {
        let query_type = match self.string("queryType").as_deref() {
            Some("equality") => Some(EncryptQuery::Equality),
            Some("range") => Some(EncryptQuery::Range),
            _ => None,
        };
        Encrypt {
            query_type,
            min: self.any("min"),
            max: self.any("max"),
            sparsity: self.int("sparsity"),
            precision: self.int("precision"),
            trim_factor: self.int("trimFactor"),
            contention: self.int("contention"),
        }
    }

    /// An attribute of a field.
    fn field_attribute(&self, name: &str) -> Option<FieldAttribute> {
        let none = AbstractField::default;
        Some(match name {
            "Field" => FieldAttribute::Field(Field {
                field: self.field(none()),
                enum_type: self.string("enumType"),
            }),
            "Id" => FieldAttribute::Id(Id {
                field: self.field(Id::default().field),
            }),
            "EmbedOne" => FieldAttribute::EmbedOne(EmbedOne(self.embedded(none()))),
            "EmbedMany" => FieldAttribute::EmbedMany(EmbedMany {
                embedded: self.embedded(EmbedMany::default().embedded.field),
                collection_class: self.string("collectionClass"),
                store_empty_array: self.flag("storeEmptyArray"),
            }),
            "ReferenceOne" => {
                FieldAttribute::ReferenceOne(ReferenceOne(self.reference(Reference::default())))
            }
            "ReferenceMany" => FieldAttribute::ReferenceMany(ReferenceMany {
                reference: self.reference(ReferenceMany::default().reference),
                collection_class: self.string("collectionClass"),
                prime: self.array("prime"),
                store_empty_array: self.flag("storeEmptyArray"),
            }),
            "File\\ChunkSize" => FieldAttribute::ChunkSize(ChunkSize),
            "File\\Filename" => FieldAttribute::Filename(Filename),
            "File\\Length" => FieldAttribute::Length(Length),
            "File\\UploadDate" => FieldAttribute::UploadDate(UploadDate),
            "File\\Metadata" => FieldAttribute::Metadata(Metadata(self.embedded(none()))),
            _ => return None,
        })
    }

    /// An attribute that says what kind of document a class is.
    fn document_attribute(&self, name: &str) -> Option<MappingAttribute> {
        Some(match name {
            "Document" => MappingAttribute::Document(Document {
                db: self.string("db"),
                collection: self.any("collection"),
                repository_class: self.string("repositoryClass"),
                indexes: self.indexes("indexes"),
                read_only: self.flag("readOnly"),
                shard_key: self.string("shardKey"),
                write_concern: self.any("writeConcern"),
            }),
            "File" => MappingAttribute::File(File {
                db: self.string("db"),
                bucket_name: self.string("bucketName"),
                repository_class: self.string("repositoryClass"),
                indexes: self.indexes("indexes"),
                read_only: self.flag("readOnly"),
                shard_key: self.string("shardKey"),
                write_concern: self.any("writeConcern"),
                chunk_size_bytes: self.int("chunkSizeBytes"),
            }),
            "View" => MappingAttribute::View(View {
                db: self.string("db"),
                view: self.string("view"),
                root_class: self.string("rootClass"),
                repository_class: self.string("repositoryClass"),
            }),
            "MappedSuperclass" => MappingAttribute::MappedSuperclass(MappedSuperclass {
                repository_class: self.string("repositoryClass"),
                collection: self.string("collection"),
            }),
            "EmbeddedDocument" => MappingAttribute::EmbeddedDocument(EmbeddedDocument),
            "QueryResultDocument" => MappingAttribute::QueryResultDocument(QueryResultDocument),
            _ => return None,
        })
    }

    /// An attribute of a class or a property that maps no field.
    fn other_attribute(&self, name: &str) -> Option<MappingAttribute> {
        Some(match name {
            "Index" => MappingAttribute::Index(self.index(&Index::default())),
            "UniqueIndex" => MappingAttribute::Index(self.index(&Index::unique())),
            "Indexes" => MappingAttribute::Indexes(self.indexes("value")),
            "SearchIndex" => MappingAttribute::SearchIndex(SearchIndex {
                name: self.string("name"),
                dynamic: self.bool("dynamic"),
                fields: self.optional_array("fields"),
                analyzer: self.string("analyzer"),
                search_analyzer: self.string("searchAnalyzer"),
                analyzers: self.optional_array("analyzers"),
                stored_source: self.any("storedSource"),
                synonyms: self.optional_array("synonyms"),
            }),
            "VectorSearchIndex" => MappingAttribute::VectorSearchIndex(VectorSearchIndex {
                fields: self.array("fields"),
                name: self.string("name"),
            }),
            "ShardKey" => MappingAttribute::ShardKey(ShardKey {
                keys: self.array("keys"),
                unique: self.bool("unique"),
                num_initial_chunks: self.int("numInitialChunks"),
            }),
            "TimeSeries" => MappingAttribute::TimeSeries(TimeSeries {
                time_field: self.text("timeField"),
                meta_field: self.string("metaField"),
                granularity: self.string("granularity"),
                expire_after_seconds: self.int("expireAfterSeconds"),
                bucket_max_span_seconds: self.int("bucketMaxSpanSeconds"),
                bucket_rounding_seconds: self.int("bucketRoundingSeconds"),
            }),
            "Validation" => MappingAttribute::Validation(Validation {
                validator: self.string("validator"),
                action: self.string("action"),
                level: self.string("level"),
            }),
            "Encrypt" => MappingAttribute::Encrypt(self.encrypt()),
            "AlsoLoad" => MappingAttribute::AlsoLoad(AlsoLoad {
                value: self.any("value"),
                name: self.string("name"),
            }),
            "Version" => MappingAttribute::Version,
            "Lock" => MappingAttribute::Lock,
            "InheritanceType" => MappingAttribute::InheritanceType(self.text("value")),
            "DiscriminatorField" => MappingAttribute::DiscriminatorField(self.text("value")),
            "DiscriminatorMap" => MappingAttribute::DiscriminatorMap(self.array("value")),
            "DiscriminatorValue" => MappingAttribute::DiscriminatorValue(self.text("value")),
            "DefaultDiscriminatorValue" => {
                MappingAttribute::DefaultDiscriminatorValue(self.text("value"))
            }
            "ChangeTrackingPolicy" => MappingAttribute::ChangeTrackingPolicy(self.text("value")),
            "ReadPreference" => {
                MappingAttribute::ReadPreference(self.text("value"), self.optional_array("tags"))
            }
            "HasLifecycleCallbacks" => MappingAttribute::HasLifecycleCallbacks,
            _ => return None,
        })
    }
}

/// The attribute of a lifecycle callback method.
fn lifecycle_attribute(name: &str) -> Option<MappingAttribute> {
    Some(MappingAttribute::LifecycleCallback(match name {
        "PrePersist" => event::PRE_PERSIST,
        "PostPersist" => event::POST_PERSIST,
        "PreUpdate" => event::PRE_UPDATE,
        "PostUpdate" => event::POST_UPDATE,
        "PreRemove" => event::PRE_REMOVE,
        "PostRemove" => event::POST_REMOVE,
        "PreLoad" => event::PRE_LOAD,
        "PostLoad" => event::POST_LOAD,
        "PreFlush" => event::PRE_FLUSH,
        _ => return None,
    }))
}

impl MappingAttribute {
    /// The attribute of a PHP class, from its named constructor arguments:
    /// `#[Field(type: 'string', nullable: true)]` is the class
    /// `Doctrine\ODM\MongoDB\Mapping\Attribute\Field` (or the name after
    /// `Attribute\` only) with `['type' => 'string', 'nullable' => true]`.
    /// An index in the list `indexes` is the array of its own arguments.
    ///
    /// # Errors
    ///
    /// There is no such attribute.
    pub fn from_arguments(class: &str, arguments: &PhpArray) -> Result<Self, Thrown> {
        let class = class.trim_start_matches('\\');
        let name = NAMESPACES
            .iter()
            .find_map(|namespace| class.strip_prefix(namespace))
            .unwrap_or(class);
        let named = Named(arguments);
        named
            .document_attribute(name)
            .or_else(|| named.field_attribute(name).map(Self::Field))
            .or_else(|| named.other_attribute(name))
            .or_else(|| lifecycle_attribute(name))
            .ok_or_else(|| {
                Thrown::new("Error", format!("Attribute class \"{class}\" not found"), 0)
            })
    }
}

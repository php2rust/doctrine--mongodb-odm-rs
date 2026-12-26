//! The properties of `ClassMetadata` by their PHP names, and the state that
//! a metadata cache keeps (`__serialize()` and `__unserialize()`).
//!
//! Upstream: none

#![expect(clippy::disallowed_types, reason = "the generator is shared")]

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::{EnumCase, GenericObject};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops, php_array};

use crate::id::GeneratorObject;
use crate::mapping::class_metadata::{
    CHANGETRACKING_DEFERRED_IMPLICIT, ClassMetadataInfo, INHERITANCE_TYPE_NONE, TimeSeries,
};
use crate::mapping::property_accessors;
use crate::{id, util};

/// The class of `$timeSeriesOptions`.
const TIME_SERIES: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Attribute\\TimeSeries";
/// The class of `TimeSeries::$granularity`.
const GRANULARITY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\TimeSeries\\Granularity";

/// `Granularity::from($value)`.
pub fn granularity_case(value: &str) -> Value {
    let mut name = value.to_owned();
    if let Some(first) = name.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    Value::Object(EnumCase::new(GRANULARITY, name, Some(Value::from(value))).object())
}

/// The names that `__sleep()` always gives.
const ALWAYS_SERIALIZED: [&str; 18] = [
    "fieldMappings",
    "associationMappings",
    "identifier",
    "name",
    "db",
    "collection",
    "readPreference",
    "readPreferenceTags",
    "writeConcern",
    "rootDocumentName",
    "generatorType",
    "generatorOptions",
    "idGenerator",
    "indexes",
    "searchIndexes",
    "shardKey",
    "timeSeriesOptions",
    "isEncrypted",
];

/// A Rust type of a property, and its PHP value.
trait Property: Sized {
    fn to_php(&self) -> Value;
    fn from_php(value: &Value) -> Result<Self, Thrown>;
}

impl Property for bool {
    fn to_php(&self) -> Value {
        Value::Bool(*self)
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        Ok(value.is_truthy())
    }
}

impl Property for i64 {
    fn to_php(&self) -> Value {
        Value::Int(*self)
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        Ok(ops::to_int(value))
    }
}

impl Property for String {
    fn to_php(&self) -> Value {
        Value::from(self.as_str())
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        util::lossy(value)
    }
}

impl Property for Value {
    fn to_php(&self) -> Value {
        self.clone()
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        Ok(value.clone())
    }
}

impl Property for PhpArray {
    fn to_php(&self) -> Value {
        Value::Array(self.clone())
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        Ok(match value {
            Value::Array(array) => array.clone(),
            _ => Self::new(),
        })
    }
}

impl Property for Key {
    fn to_php(&self) -> Value {
        Value::from(self.clone())
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        Ok(match value {
            Value::Int(int) => Self::Int(*int),
            other => Self::from(util::lossy(other)?.as_str()),
        })
    }
}

impl<T: Property> Property for Option<T> {
    fn to_php(&self) -> Value {
        self.as_ref().map_or(Value::Null, Property::to_php)
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        if value.is_null() {
            return Ok(None);
        }
        T::from_php(value).map(Some)
    }
}

impl<T: Property> Property for Vec<T> {
    fn to_php(&self) -> Value {
        Value::Array(PhpArray::list(self.iter().map(Property::to_php)))
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        PhpArray::from_php(value)?
            .values()
            .map(T::from_php)
            .collect()
    }
}

/// An array by name, in order.
impl<T: Property> Property for Vec<(String, T)> {
    fn to_php(&self) -> Value {
        Value::Array(
            self.iter()
                .map(|(name, value)| (Key::from(name.as_str()), value.to_php()))
                .collect(),
        )
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        PhpArray::from_php(value)?
            .iter()
            .map(|(name, value)| {
                let name = String::from_utf8_lossy(&name.bytes()).into_owned();
                Ok((name, T::from_php(value)?))
            })
            .collect()
    }
}

#[expect(
    clippy::disallowed_types,
    reason = "the metadata shares its generator with PHP code"
)]
impl Property for Arc<dyn id::IdGenerator> {
    fn to_php(&self) -> Value {
        Value::new_object(GeneratorObject(Self::clone(self)))
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        value
            .as_object()
            .and_then(|object| object.downcast_ref::<GeneratorObject>())
            .map(|object| Self::clone(&object.0))
            .ok_or_else(|| {
                Thrown::new(
                    "TypeError",
                    format!(
                        "Cannot assign {} to property Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata::$idGenerator",
                        value.debug_type()
                    ),
                    0,
                )
            })
    }
}

impl Property for TimeSeries {
    fn to_php(&self) -> Value {
        let granularity = self
            .granularity
            .as_ref()
            .map(|value| granularity_case(value));
        Value::new_object(GenericObject::new(
            TIME_SERIES,
            php_array! {
                "timeField" => self.time_field.as_str(),
                "metaField" => self.meta_field.to_php(),
                "granularity" => util::nullable(granularity),
                "expireAfterSeconds" => self.expire_after_seconds.to_php(),
                "bucketMaxSpanSeconds" => self.bucket_max_span_seconds.to_php(),
                "bucketRoundingSeconds" => self.bucket_rounding_seconds.to_php(),
            },
        ))
    }

    fn from_php(value: &Value) -> Result<Self, Thrown> {
        let properties = value
            .as_object()
            .map_or_default(|object| object.properties());
        let get = |name: &str| {
            properties
                .get(&Key::from(name))
                .cloned()
                .unwrap_or_default()
        };
        let granularity = match get("granularity") {
            Value::Object(object) => object
                .properties()
                .get(&Key::from("value"))
                .cloned()
                .unwrap_or_default(),
            other => other,
        };
        Ok(Self {
            time_field: Property::from_php(&get("timeField"))?,
            meta_field: Property::from_php(&get("metaField"))?,
            granularity: Property::from_php(&granularity)?,
            expire_after_seconds: Property::from_php(&get("expireAfterSeconds"))?,
            bucket_max_span_seconds: Property::from_php(&get("bucketMaxSpanSeconds"))?,
            bucket_rounding_seconds: Property::from_php(&get("bucketRoundingSeconds"))?,
        })
    }
}

macro_rules! properties {
    ($($name:literal => $field:ident,)*) => {
        /// The names of the properties.
        const NAMES: &[&str] = &[$($name),*];

        impl ClassMetadataInfo {
            /// `$metadata->$name`: `None` for a name that is no property.
            pub fn property(&self, name: &str) -> Option<Value> {
                match name {
                    $($name => Some(self.$field.to_php()),)*
                    _ => None,
                }
            }

            /// `$metadata->$name = $value`: `false` for a name that is no
            /// property.
            ///
            /// # Errors
            ///
            /// The value has not the type of the property.
            pub fn set_property(&mut self, name: &str, value: &Value) -> Result<bool, Thrown> {
                match name {
                    $($name => self.$field = Property::from_php(value)?,)*
                    _ => return Ok(false),
                }
                Ok(true)
            }
        }
    };
}

properties! {
    "name" => name,
    "db" => db,
    "collection" => collection,
    "collectionCapped" => collection_capped,
    "collectionSize" => collection_size,
    "collectionMax" => collection_max,
    "readPreference" => read_preference,
    "readPreferenceTags" => read_preference_tags,
    "writeConcern" => write_concern,
    "identifier" => identifier,
    "indexes" => indexes,
    "searchIndexes" => search_indexes,
    "shardKey" => shard_key,
    "validator" => validator,
    "validationAction" => validation_action,
    "validationLevel" => validation_level,
    "customRepositoryClassName" => custom_repository_class_name,
    "generatorType" => generator_type,
    "generatorOptions" => generator_options,
    "idGenerator" => id_generator,
    "fieldMappings" => field_mappings,
    "associationMappings" => association_mappings,
    "alsoLoadMethods" => also_load_methods,
    "lifecycleCallbacks" => lifecycle_callbacks,
    "discriminatorField" => discriminator_field,
    "discriminatorMap" => discriminator_map,
    "discriminatorValue" => discriminator_value,
    "defaultDiscriminatorValue" => default_discriminator_value,
    "parentClasses" => parent_classes,
    "subClasses" => sub_classes,
    "rootDocumentName" => root_document_name,
    "inheritanceType" => inheritance_type,
    "changeTrackingPolicy" => change_tracking_policy,
    "isMappedSuperclass" => is_mapped_superclass,
    "isEmbeddedDocument" => is_embedded_document,
    "isQueryResultDocument" => is_query_result_document,
    "isView" => is_view,
    "rootClass" => root_class,
    "isFile" => is_file,
    "isEncrypted" => is_encrypted,
    "isReadOnly" => is_read_only,
    "isVersioned" => is_versioned,
    "versionField" => version_field,
    "isLockable" => is_lockable,
    "lockField" => lock_field,
    "bucketName" => bucket_name,
    "chunkSizeBytes" => chunk_size_bytes,
    "timeSeriesOptions" => time_series_options,
}

impl ClassMetadataInfo {
    /// The public properties, by name.
    pub fn properties(&self) -> PhpArray {
        NAMES
            .iter()
            .filter_map(|name| Some((Key::from(*name), self.property(name)?)))
            .collect()
    }

    /// `__sleep()`: the names of the properties that a cache keeps.
    pub fn serialized_properties(&self) -> Vec<&'static str> {
        let mut names = ALWAYS_SERIALIZED.to_vec();
        let mut add = |condition: bool, more: &[&'static str]| {
            if condition {
                names.extend_from_slice(more);
            }
        };
        add(
            self.change_tracking_policy != CHANGETRACKING_DEFERRED_IMPLICIT,
            &["changeTrackingPolicy"],
        );
        add(
            self.custom_repository_class_name
                .as_ref()
                .is_some_and(|name| !name.is_empty()),
            &["customRepositoryClassName"],
        );
        add(
            self.inheritance_type != INHERITANCE_TYPE_NONE || self.discriminator_field.is_some(),
            &[
                "inheritanceType",
                "discriminatorField",
                "discriminatorValue",
                "discriminatorMap",
                "defaultDiscriminatorValue",
                "parentClasses",
                "subClasses",
            ],
        );
        add(self.is_mapped_superclass, &["isMappedSuperclass"]);
        add(self.is_embedded_document, &["isEmbeddedDocument"]);
        add(self.is_query_result_document, &["isQueryResultDocument"]);
        add(self.is_view, &["isView", "rootClass"]);
        add(self.is_file, &["isFile", "bucketName", "chunkSizeBytes"]);
        add(self.is_versioned, &["isVersioned", "versionField"]);
        add(self.is_lockable, &["isLockable", "lockField"]);
        add(
            !self.lifecycle_callbacks.is_empty(),
            &["lifecycleCallbacks"],
        );
        add(
            self.collection_capped,
            &["collectionCapped", "collectionSize", "collectionMax"],
        );
        add(self.is_read_only, &["isReadOnly"]);
        add(
            !self.validator.is_null(),
            &["validator", "validationAction", "validationLevel"],
        );
        names
    }

    /// `__serialize()`: the state that a metadata cache keeps.
    pub fn serialize(&self) -> PhpArray {
        self.serialized_properties()
            .into_iter()
            .filter_map(|name| Some((Key::from(name), self.property(name)?)))
            .collect()
    }

    /// `__unserialize($data)`: the metadata of the class `$data['name']`,
    /// with the accessors of its fields.
    ///
    /// # Errors
    ///
    /// The class or one of the properties does not exist, or a value has not
    /// the type of its property.
    pub fn unserialize(data: &PhpArray) -> Result<Self, Thrown> {
        let name = util::string(data, "name").unwrap_or_default();
        let mut metadata = Self::new(&name)?;
        for (name, value) in data {
            metadata.set_property(&String::from_utf8_lossy(&name.bytes()), value)?;
        }
        for (field, mapping) in &metadata.field_mappings {
            let declared =
                util::string(mapping, "declared").unwrap_or_else(|| metadata.name.clone());
            let mut accessor = property_accessors::create_property_accessor(&declared, field)?;
            if let Some(enum_type) = util::string(mapping, "enumType") {
                accessor = property_accessors::enum_property_accessor(accessor, &enum_type);
            }
            metadata.property_accessors.insert(field.clone(), accessor);
        }
        Ok(metadata)
    }
}

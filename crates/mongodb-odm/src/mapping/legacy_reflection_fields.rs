//! `Doctrine\ODM\MongoDB\Mapping\LegacyReflectionFields`: the deprecated
//! `ClassMetadata::$reflFields`.
//!
//! Upstream: doctrine/mongodb-odm src/Mapping/LegacyReflectionFields.php src/Mapping/PropertyAccessors/ReflectionReadonlyProperty.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_persistence::php_reflection::ReflectionProperty;

use crate::mapping::class_metadata::ClassMetadata;
use crate::mapping::property_accessors::{self, Accessor};
use crate::{deprecation, util};

/// `LegacyReflectionFields`: the reflection properties of the mapped fields.
#[derive(Debug, Clone, Copy)]
pub struct LegacyReflectionFields<'a> {
    class: &'a ClassMetadata,
}

fn deprecated() -> Result<(), Thrown> {
    deprecation::trigger(
        "2.14",
        "Access to ClassMetadata::$reflFields is deprecated and will be removed in Doctrine ODM 3.0.",
    )
}

impl<'a> LegacyReflectionFields<'a> {
    /// `new LegacyReflectionFields($classMetadata, $reflectionService)`.
    pub const fn new(class: &'a ClassMetadata) -> Self {
        Self { class }
    }

    /// `isset($reflFields[$offset])`.
    ///
    /// # Errors
    ///
    /// What an error handler throws for the deprecation.
    pub fn offset_exists(self, offset: &str) -> Result<bool, Thrown> {
        deprecated()?;
        Ok(self.class.read().property_accessors.contains_key(offset))
    }

    /// `$reflFields[$field]`.
    ///
    /// # Errors
    ///
    /// `OutOfBoundsException` for a field that the class does not have.
    #[expect(
        clippy::significant_drop_tightening,
        reason = "what the guard gives is used to the end"
    )]
    pub fn offset_get(self, field: &str) -> Result<Accessor, Thrown> {
        deprecated()?;
        let info = self.class.read();
        if !info.property_accessors.contains_key(field) {
            return Err(Thrown::new(
                "OutOfBoundsException",
                format!("Unknown field: {} ::${field}", info.name),
                0,
            ));
        }
        let mapping = info.field_mapping(field);
        let of_mapping = |name| mapping.and_then(|mapping| util::string(mapping, name));
        let class_name = of_mapping("inherited")
            .or_else(|| of_mapping("declared"))
            .unwrap_or_else(|| info.name.clone());
        let accessor =
            property_accessors::reflection_accessor(ReflectionProperty::new(&class_name, field)?)?;
        Ok(match of_mapping("enumType") {
            Some(enum_type) => property_accessors::enum_property_accessor(accessor, &enum_type),
            None => accessor,
        })
    }

    /// `foreach ($reflFields as $field => $property)`.
    ///
    /// # Errors
    ///
    /// What [`offset_get`](Self::offset_get) throws.
    pub fn pairs(self) -> Result<Vec<(String, Accessor)>, Thrown> {
        deprecated()?;
        let mut names: Vec<String> = self
            .class
            .read()
            .property_accessors
            .keys()
            .cloned()
            .collect();
        names.sort_unstable();
        names
            .into_iter()
            .map(|name| {
                let property = self.offset_get(&name)?;
                Ok((name, property))
            })
            .collect()
    }

    /// `count($reflFields)`.
    ///
    /// # Errors
    ///
    /// What an error handler throws for the deprecation.
    pub fn count(self) -> Result<usize, Thrown> {
        deprecated()?;
        Ok(self.class.read().property_accessors.len())
    }
}

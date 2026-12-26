//! `Doctrine\ODM\MongoDB\Mapping`: class metadata, the attribute driver,
//! the metadata factory and the mapping attributes.
//!
//! Upstream: none

mod attribute_arguments;
pub mod attribute_driver;
pub mod attributes;
pub mod class_metadata;
mod class_metadata_accessors;
pub mod class_metadata_factory;
pub(crate) mod class_metadata_properties;
pub mod legacy_reflection_fields;
pub mod mapping_exception;
pub mod property_accessors;
pub mod xml_driver;
pub mod xml_element;

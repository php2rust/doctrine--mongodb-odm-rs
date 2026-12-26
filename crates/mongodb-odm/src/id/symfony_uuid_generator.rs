//! `Doctrine\ODM\MongoDB\Id\SymfonyUuidGenerator`.
//!
//! Upstream: doctrine/mongodb-odm src/Id/SymfonyUuidGenerator.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, php_array};

use super::IdGenerator;
use crate::document_manager::DocumentManager;
use crate::mongodb_exception;
use crate::uuid::{self, UUID_V1, UUID_V4, UUID_V7};

const SUPPORTED_TYPES: [&str; 3] = [UUID_V1, UUID_V4, UUID_V7];

/// `SymfonyUuidGenerator`: a new object of a UUID class.
#[derive(Debug, Clone, Copy)]
pub struct SymfonyUuidGenerator {
    uuid_class: &'static str,
}

impl SymfonyUuidGenerator {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Id\\SymfonyUuidGenerator";

    /// `new SymfonyUuidGenerator($class)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for another class than `UuidV1`, `UuidV4`
    /// and `UuidV7`.
    pub fn new(class: &str) -> Result<Self, Thrown> {
        SUPPORTED_TYPES
            .into_iter()
            .find(|known| *known == class)
            .map(|uuid_class| Self { uuid_class })
            .ok_or_else(|| {
                mongodb_exception::invalid_argument(format!(
                    "Invalid UUID type \"{class}\". Expected one of: {}.",
                    SUPPORTED_TYPES.join(", ")
                ))
            })
    }
}

impl IdGenerator for SymfonyUuidGenerator {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn generate(&self, _dm: &DocumentManager, _document: &Object) -> Result<Value, Thrown> {
        uuid::generate(self.uuid_class)
    }

    fn properties(&self) -> PhpArray {
        php_array! { "\0Doctrine\\ODM\\MongoDB\\Id\\SymfonyUuidGenerator\0class" => self.uuid_class }
    }
}

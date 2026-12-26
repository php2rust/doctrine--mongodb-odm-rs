//! `Symfony\Component\Uid\Uuid` in the `uuid` type and the automatic
//! identifiers: symfony/uid is an optional package of the ODM, and the
//! `uid` feature of this crate.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{Thrown, Value};

/// `Symfony\Component\Uid\UuidV1`.
pub const UUID_V1: &str = "Symfony\\Component\\Uid\\UuidV1";
/// `Symfony\Component\Uid\UuidV4`.
pub const UUID_V4: &str = "Symfony\\Component\\Uid\\UuidV4";
/// `Symfony\Component\Uid\UuidV7`.
pub const UUID_V7: &str = "Symfony\\Component\\Uid\\UuidV7";

#[cfg(feature = "uid")]
mod package {
    use php2rs_compatibility_tools::value::{Thrown, Value};
    use symfony_uid::value::{Uid, UidValue};
    use symfony_uid::{AbstractUid as _, Uuid, UuidClass};

    use super::{UUID_V1, UUID_V4};

    fn thrown(error: &symfony_uid::exception::Error) -> Thrown {
        Thrown::new(error.class().name(), error.message(), 0)
    }

    pub fn generate(class: &str) -> Result<Value, Thrown> {
        let class = match class {
            UUID_V1 => UuidClass::V1,
            UUID_V4 => UuidClass::V4,
            _ => UuidClass::V7,
        };
        Uuid::new_of(class, None)
            .map(|uuid| UidValue::value(Uid::Uuid(uuid)))
            .map_err(|error| thrown(&error))
    }

    pub fn bytes_of(value: &Value) -> Option<Vec<u8>> {
        match UidValue::of(value)? {
            Uid::Uuid(uuid) => Some(uuid.to_binary()),
            Uid::Ulid(_) => None,
        }
    }

    pub fn from_string(uuid: &[u8]) -> Result<Value, Thrown> {
        Uuid::from_string(uuid)
            .map(|uuid| UidValue::value(Uid::Uuid(uuid)))
            .map_err(|error| thrown(&error))
    }
}

#[cfg(not(feature = "uid"))]
mod package {
    use php2rs_compatibility_tools::value::{Thrown, Value};

    fn not_found(class: &str) -> Thrown {
        Thrown::new("Error", format!("Class \"{class}\" not found"), 0)
    }

    pub fn generate(class: &str) -> Result<Value, Thrown> {
        Err(not_found(class))
    }

    pub const fn bytes_of(_value: &Value) -> Option<Vec<u8>> {
        None
    }

    pub fn from_string(_uuid: &[u8]) -> Result<Value, Thrown> {
        Err(not_found("Symfony\\Component\\Uid\\Uuid"))
    }
}

/// `new $class()`: a new UUID.
pub(crate) fn generate(class: &str) -> Result<Value, Thrown> {
    package::generate(class)
}

/// `$value->toBinary()` when `$value instanceof Uuid`.
pub(crate) fn bytes_of(value: &Value) -> Option<Vec<u8>> {
    package::bytes_of(value)
}

/// `Uuid::fromString($uuid)` and `Uuid::fromBinary($uuid)`.
pub(crate) fn from_string(uuid: &[u8]) -> Result<Value, Thrown> {
    package::from_string(uuid)
}

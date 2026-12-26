//! `Doctrine\ODM\MongoDB\Types\BinaryUuidType`.
//!
//! Upstream: doctrine/mongodb-odm src/Types/BinaryUuidType.php

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::Binary;

use super::Type;
use crate::{mongodb_exception, uuid};

/// `BinaryUuidType`: a `Uuid` object as a BSON UUID.
#[derive(Debug, Default, Clone, Copy)]
pub struct BinaryUuidType;

impl BinaryUuidType {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Types\\BinaryUuidType";
}

/// The BSON UUID of these 16 bytes.
fn binary(bytes: Vec<u8>) -> Result<Value, Thrown> {
    Ok(Binary::new(bytes, i64::from(Binary::TYPE_UUID))?.object())
}

impl Type for BinaryUuidType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() || super::binary_of(value).is_some() {
            return Ok(value.clone());
        }
        if let Some(bytes) = uuid::bytes_of(value) {
            return binary(bytes);
        }
        let Value::String(text) = value else {
            return Err(mongodb_exception::invalid_argument(format!(
                "Invalid data type {} received for UUID",
                value.debug_type()
            )));
        };
        let uuid = uuid::from_string(text.as_bytes())?;
        binary(uuid::bytes_of(&uuid).unwrap_or_default())
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if uuid::bytes_of(value).is_some() {
            return Ok(value.clone());
        }
        let Some(binary) = super::binary_of(value) else {
            return Err(mongodb_exception::invalid_argument(format!(
                "Invalid data of type \"{}\" received for Uuid",
                value.debug_type()
            )));
        };
        if binary.subtype() != Binary::TYPE_UUID {
            return Err(mongodb_exception::invalid_argument(format!(
                "Invalid binary data of type {} received for Uuid",
                binary.subtype()
            )));
        }
        uuid::from_string(binary.data().as_bytes())
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_php_value(value)
    }
}

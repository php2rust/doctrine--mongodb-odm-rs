//! `Doctrine\ODM\MongoDB\Types\AbstractVectorType` and its subclasses.
//!
//! Upstream: doctrine/mongodb-odm src/Types/AbstractVectorType.php src/Types/VectorFloat32Type.php src/Types/VectorInt8Type.php src/Types/VectorPackedBitType.php

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::{Binary, VectorType};

use super::Type;
use crate::mongodb_exception;

/// `VectorFloat32Type`, `VectorInt8Type` or `VectorPackedBitType`: an array
/// of numbers as a BSON vector.
#[derive(Debug, Clone, Copy)]
pub struct VectorFieldType {
    class: &'static str,
    vector_type: VectorType,
}

impl VectorFieldType {
    /// `VectorFloat32Type`.
    pub const FLOAT32: Self = Self {
        class: "Doctrine\\ODM\\MongoDB\\Types\\VectorFloat32Type",
        vector_type: VectorType::Float32,
    };
    /// `VectorInt8Type`.
    pub const INT8: Self = Self {
        class: "Doctrine\\ODM\\MongoDB\\Types\\VectorInt8Type",
        vector_type: VectorType::Int8,
    };
    /// `VectorPackedBitType`.
    pub const PACKED_BIT: Self = Self {
        class: "Doctrine\\ODM\\MongoDB\\Types\\VectorPackedBitType",
        vector_type: VectorType::PackedBit,
    };

    /// Refuses a vector with elements of another type.
    fn check_vector_type(&self, binary: &Binary) -> Result<(), Thrown> {
        let vector_type = binary.vector_type()?;
        if vector_type != self.vector_type {
            return Err(mongodb_exception::invalid_argument(format!(
                "Invalid binary vector data of vector type {} received for vector field, expected vector type {}",
                vector_type.name(),
                self.vector_type.name()
            )));
        }
        Ok(())
    }
}

impl Type for VectorFieldType {
    fn class(&self) -> &str {
        self.class
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        match value {
            Value::Null => return Ok(Value::Null),
            Value::Array(vector) => {
                return Ok(Binary::from_vector(vector, self.vector_type)?.object());
            }
            _ => {}
        }
        let Some(binary) = super::binary_of(value) else {
            return Err(mongodb_exception::invalid_argument(format!(
                "Invalid data type {} received for vector field, expected null, array or MongoDB\\BSON\\Binary",
                value.debug_type()
            )));
        };
        if binary.subtype() != Binary::TYPE_VECTOR {
            return Err(mongodb_exception::invalid_argument(format!(
                "Invalid binary data of type {} received for vector field, expected binary type {}",
                binary.subtype(),
                Binary::TYPE_VECTOR
            )));
        }
        self.check_vector_type(binary)?;
        Ok(value.clone())
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if matches!(value, Value::Null | Value::Array(_)) {
            return Ok(value.clone());
        }
        let Some(binary) = super::binary_of(value) else {
            return Err(mongodb_exception::invalid_argument(format!(
                "Invalid data of type \"{}\" received for vector field",
                value.debug_type()
            )));
        };
        if binary.subtype() != Binary::TYPE_VECTOR {
            return Err(mongodb_exception::invalid_argument(format!(
                "Invalid binary data of type {} received for vector field",
                binary.subtype()
            )));
        }
        self.check_vector_type(binary)?;
        binary.to_array().map(Value::Array)
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_php_value(value)
    }
}

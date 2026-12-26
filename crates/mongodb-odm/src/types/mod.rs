//! The mapping types (`Doctrine\ODM\MongoDB\Types\Type` and its
//! subclasses): conversions between PHP values and BSON values, and the
//! registry of type names.
//!
//! A type's `closureToPHP()` is PHP code the hydrator generator inlines;
//! here [`Type::closure_to_php`] runs what that code does.
//!
//! Upstream: doctrine/mongodb-odm src/Types/Type.php src/Types/IdType.php src/Types/IntIdType.php src/Types/CustomIdType.php src/Types/BooleanType.php src/Types/IntType.php src/Types/Int64Type.php src/Types/FloatType.php src/Types/StringType.php src/Types/DateType.php src/Types/DateImmutableType.php src/Types/KeyType.php src/Types/TimestampType.php src/Types/BinDataType.php src/Types/BinDataFuncType.php src/Types/BinDataByteArrayType.php src/Types/BinDataUUIDType.php src/Types/BinDataUUIDRFC4122Type.php src/Types/BinDataMD5Type.php src/Types/BinDataCustomType.php src/Types/HashType.php src/Types/CollectionType.php src/Types/ObjectIdType.php src/Types/RawType.php src/Types/Incrementable.php src/Types/Versionable.php src/Types/ClosureToPHP.php src/Types/InvalidTypeException.php

#![expect(
    clippy::disallowed_types,
    reason = "a type is a flyweight PHP object shared by the registry and every mapping (`Type::getType()`)"
)]

mod binary_uuid_type;
mod decimal128_type;
mod vector_type;

use std::fmt;
use std::sync::{Arc, LazyLock, RwLock};

pub use binary_uuid_type::BinaryUuidType;
pub use decimal128_type::{Decimal128Type, bcscale};
use php2rs_compatibility_tools::value::datetime::{
    DateTime, DateTimeImmutable, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::object::{self, StdClass};
use php2rs_compatibility_tools::value::{
    Object, PhpArray, PhpObject, Thrown, Value, date_create, numeric, ops,
};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::{
    Binary, Int64, MaxKey, MinKey, ObjectId, Regex, Timestamp, UtcDateTime,
};
pub use vector_type::VectorFieldType;

use crate::mapping::mapping_exception;
use crate::mongodb_exception::{self, INVALID_TYPE_EXCEPTION};
use crate::poison::IgnorePoison;
use crate::util;

/// `Type::ID`.
pub const ID: &str = "id";
/// `Type::CUSTOMID`.
pub const CUSTOMID: &str = "custom_id";
/// `Type::BOOL`.
pub const BOOL: &str = "bool";
/// `Type::INT`.
pub const INT: &str = "int";
/// `Type::INT64`.
pub const INT64: &str = "int64";
/// `Type::FLOAT`.
pub const FLOAT: &str = "float";
/// `Type::STRING`.
pub const STRING: &str = "string";
/// `Type::DATE`.
pub const DATE: &str = "date";
/// `Type::DATE_IMMUTABLE`.
pub const DATE_IMMUTABLE: &str = "date_immutable";
/// `Type::KEY`.
pub const KEY: &str = "key";
/// `Type::TIMESTAMP`.
pub const TIMESTAMP: &str = "timestamp";
/// `Type::BINDATA`.
pub const BINDATA: &str = "bin";
/// `Type::BINDATAFUNC`.
pub const BINDATAFUNC: &str = "bin_func";
/// `Type::BINDATABYTEARRAY`.
pub const BINDATABYTEARRAY: &str = "bin_bytearray";
/// `Type::BINDATAUUID`.
pub const BINDATAUUID: &str = "bin_uuid";
/// `Type::BINDATAUUIDRFC4122`.
pub const BINDATAUUIDRFC4122: &str = "bin_uuid_rfc4122";
/// `Type::BINDATAMD5`.
pub const BINDATAMD5: &str = "bin_md5";
/// `Type::BINDATACUSTOM`.
pub const BINDATACUSTOM: &str = "bin_custom";
/// `Type::HASH`.
pub const HASH: &str = "hash";
/// `Type::COLLECTION`.
pub const COLLECTION: &str = "collection";
/// `Type::OBJECTID`.
pub const OBJECTID: &str = "object_id";
/// `Type::RAW`.
pub const RAW: &str = "raw";
/// `Type::DECIMAL128`.
pub const DECIMAL128: &str = "decimal128";
/// `Type::UUID`.
pub const UUID: &str = "uuid";
/// `Type::VECTOR_FLOAT32`.
pub const VECTOR_FLOAT32: &str = "vector_float32";
/// `Type::VECTOR_INT8`.
pub const VECTOR_INT8: &str = "vector_int8";
/// `Type::VECTOR_PACKED_BIT`.
pub const VECTOR_PACKED_BIT: &str = "vector_packed_bit";
/// `Type::INTID` (deprecated).
pub const INTID: &str = "int_id";
/// `Type::INTEGER` (deprecated).
pub const INTEGER: &str = "integer";
/// `Type::BOOLEAN` (deprecated).
pub const BOOLEAN: &str = "boolean";

/// A mapping type.
pub trait Type: Send + Sync + fmt::Debug {
    /// The PHP class (`$type::class`).
    fn class(&self) -> &str;

    /// `convertToDatabaseValue($value)`.
    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(value.clone())
    }

    /// `convertToPHPValue($value)`.
    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(value.clone())
    }

    /// What the code of `closureToPHP()` computes for `$value` (the
    /// hydrator calls it for values that are not `null`): `$return =
    /// $value;` by default.
    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(value.clone())
    }

    /// `$type instanceof Incrementable`: `diff($old, $new)`.
    fn diff(&self, old: &Value, new: &Value) -> Option<Result<Value, Thrown>> {
        let _ = (old, new);
        None
    }

    /// `$type instanceof Versionable`: `getNextVersion($current)`.
    fn next_version(&self, current: &Value) -> Option<Result<Value, Thrown>> {
        let _ = current;
        None
    }

    /// `$type instanceof Incrementable`.
    fn is_incrementable(&self) -> bool {
        self.diff(&Value::Int(0), &Value::Int(0)).is_some()
    }

    /// `$type instanceof Versionable`.
    fn is_versionable(&self) -> bool {
        self.next_version(&Value::Int(0)).is_some()
    }
}

macro_rules! simple_type {
    ($name:ident, $class:literal) => {
        #[doc = concat!("`Doctrine\\ODM\\MongoDB\\Types\\", $class, "`.")]
        #[derive(Debug, Default, Clone, Copy)]
        pub struct $name;

        impl $name {
            /// The PHP class.
            pub const CLASS: &'static str = concat!("Doctrine\\ODM\\MongoDB\\Types\\", $class);
        }
    };
}

simple_type!(IdType, "IdType");
simple_type!(IntType, "IntType");
simple_type!(IntIdType, "IntIdType");
simple_type!(Int64Type, "Int64Type");
simple_type!(CustomIdType, "CustomIdType");
simple_type!(BooleanType, "BooleanType");
simple_type!(FloatType, "FloatType");
simple_type!(StringType, "StringType");
simple_type!(DateType, "DateType");
simple_type!(DateImmutableType, "DateImmutableType");
simple_type!(KeyType, "KeyType");
simple_type!(TimestampType, "TimestampType");
simple_type!(HashType, "HashType");
simple_type!(CollectionType, "CollectionType");
simple_type!(ObjectIdType, "ObjectIdType");
simple_type!(RawType, "RawType");

/// `(string) $value`.
fn string_cast(value: &Value) -> Result<Value, Thrown> {
    ops::to_string(value).map(Value::String)
}

/// `(int) $value`; an `Int64` casts to its integer, as ext-mongodb's cast
/// handler gives it.
fn int_cast(value: &Value) -> Value {
    if let Some(int) = value.as_object().and_then(|o| o.downcast_ref::<Int64>()) {
        return Value::Int(int.value());
    }
    Value::Int(numeric::int_cast(value))
}

/// `(float) $value`.
fn float_cast(value: &Value) -> Value {
    if let Some(int) = value.as_object().and_then(|o| o.downcast_ref::<Int64>()) {
        #[expect(clippy::cast_precision_loss, reason = "PHP's (float) cast")]
        return Value::Float(int.value() as f64);
    }
    Value::Float(numeric::float_cast(value))
}

/// The BSON binary value that this value is.
fn binary_of(value: &Value) -> Option<&Binary> {
    value.as_object().and_then(|o| o.downcast_ref::<Binary>())
}

fn object_id_of(value: &Value) -> Option<ObjectId> {
    value
        .as_object()
        .and_then(|o| o.downcast_ref::<ObjectId>())
        .copied()
}

impl Type for IdType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        if object_id_of(value).is_some() {
            return Ok(value.clone());
        }
        let text = ops::to_string(value)?;
        Ok(ObjectId::parse(text.as_bytes())
            .unwrap_or_else(|_| ObjectId::generate())
            .object())
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(object_id_of(value).map_or_else(|| value.clone(), |id| Value::from(id.to_hex())))
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_php_value(value)
    }
}

fn int_convert(value: &Value) -> Value {
    if value.is_null() {
        Value::Null
    } else {
        int_cast(value)
    }
}

fn int_diff(old: &Value, new: &Value) -> Result<Value, Thrown> {
    ops::sub(new, old)
}

fn int_next_version(current: &Value) -> Value {
    Value::Int(numeric::int_cast(current).saturating_add(1).max(1))
}

impl Type for IntType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(int_convert(value))
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(int_convert(value))
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(int_cast(value))
    }

    fn diff(&self, old: &Value, new: &Value) -> Option<Result<Value, Thrown>> {
        Some(int_diff(old, new))
    }

    fn next_version(&self, current: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(int_next_version(current)))
    }
}

impl Type for IntIdType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(int_convert(value))
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(int_convert(value))
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(int_cast(value))
    }

    fn diff(&self, old: &Value, new: &Value) -> Option<Result<Value, Thrown>> {
        Some(int_diff(old, new))
    }

    fn next_version(&self, current: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(int_next_version(current)))
    }
}

impl Type for Int64Type {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null()
            || value
                .as_object()
                .is_some_and(|o| o.downcast_ref::<Int64>().is_some())
        {
            return Ok(value.clone());
        }
        Ok(Int64::new(numeric::int_cast(value)).object())
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(int_convert(value))
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(int_cast(value))
    }

    fn diff(&self, old: &Value, new: &Value) -> Option<Result<Value, Thrown>> {
        Some(int_diff(old, new))
    }

    fn next_version(&self, current: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(int_next_version(current)))
    }
}

impl Type for CustomIdType {
    fn class(&self) -> &str {
        Self::CLASS
    }
}

impl Type for RawType {
    fn class(&self) -> &str {
        Self::CLASS
    }
}

impl Type for BooleanType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(if value.is_null() {
            Value::Null
        } else {
            Value::Bool(value.is_truthy())
        })
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_database_value(value)
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(Value::Bool(value.is_truthy()))
    }
}

impl Type for FloatType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(if value.is_null() {
            Value::Null
        } else {
            float_cast(value)
        })
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_database_value(value)
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(float_cast(value))
    }

    fn diff(&self, old: &Value, new: &Value) -> Option<Result<Value, Thrown>> {
        Some(ops::sub(new, old).map(|d| float_cast(&d)))
    }
}

impl Type for StringType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null()
            || value
                .as_object()
                .is_some_and(|o| o.downcast_ref::<Regex>().is_some())
        {
            return Ok(value.clone());
        }
        string_cast(value)
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        string_cast(value)
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        string_cast(value)
    }
}

/// The date a `DateTime` or `DateTimeImmutable` object holds.
pub fn date_of(object: &dyn PhpObject) -> Option<DateTimeImmutable> {
    if let Some(date) = object.downcast_ref::<DateTimeImmutable>() {
        return Some(date.clone());
    }
    object.downcast_ref::<DateTime>().map(DateTime::get)
}

/// PHP's `round($value, 6)`.
fn round6(value: f64) -> f64 {
    (value * 1_000_000.0).round() / 1_000_000.0
}

/// `new DateTime()` at `$seconds` with `$microseconds` (`craftDateTime()`),
/// in the default time zone.
fn craft_date_time(seconds: i64, microseconds: u32) -> DateTimeImmutable {
    DateTimeImmutable::from_timestamp(seconds, microseconds, date_default_timezone_get())
}

fn could_not_convert(value: &Value) -> Thrown {
    let shown = if util::is_scalar(value) {
        format!(
            "\"{}\"",
            ops::to_string(value).map_or_default(|s| s.to_string_lossy().into_owned())
        )
    } else {
        util::gettype(value).to_owned()
    };
    mongodb_exception::invalid_argument(format!("Could not convert {shown} to a date value"))
}

impl DateType {
    /// `DateType::getDateTime($value)`: a `DateTimeInterface` is returned
    /// as is; a `UTCDateTime`, a timestamp or a date string becomes a
    /// `DateTime`.
    pub fn get_date_time(value: &Value) -> Result<Value, Thrown> {
        if let Value::Object(object) = value {
            if object.instance_of("DateTimeInterface") {
                return Ok(value.clone());
            }
            if let Some(date) = object.downcast_ref::<UtcDateTime>() {
                return Ok(DateTime::object(
                    date.date().set_timezone(date_default_timezone_get()),
                ));
            }
            return Err(could_not_convert(value));
        }
        let numeric = match value {
            Value::Int(_) | Value::Float(_) => true,
            Value::String(s) => numeric::is_numeric(s.as_bytes()),
            _ => false,
        };
        if numeric {
            let float = numeric::float_cast(value);
            let seconds = numeric::float_to_int(float);
            #[expect(clippy::cast_precision_loss, reason = "PHP's float arithmetic")]
            let fraction = (round6(float - seconds as f64)).abs() * 1_000_000.0;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "PHP's (int) cast of a fraction of a second"
            )]
            let microseconds = fraction as u32;
            return Ok(DateTime::object(craft_date_time(seconds, microseconds)));
        }
        if let Value::String(text) = value
            && let Ok(Ok(date)) = date_create::date_create(text.as_bytes(), None)
        {
            return Ok(DateTime::object(date));
        }
        Err(could_not_convert(value))
    }

    fn to_database(
        value: &Value,
        get: fn(&Value) -> Result<Value, Thrown>,
    ) -> Result<Value, Thrown> {
        if value.is_null()
            || value
                .as_object()
                .is_some_and(|o| o.downcast_ref::<UtcDateTime>().is_some())
        {
            return Ok(value.clone());
        }
        let date = get(value)?;
        let date = date
            .as_object()
            .and_then(|o| date_of(&**o))
            .ok_or_else(|| could_not_convert(value))?;
        Ok(utc_date_time(&date).object())
    }
}

/// `new UTCDateTime($dateTime)`: the milliseconds, the microseconds
/// truncated.
pub fn utc_date_time(date: &DateTimeImmutable) -> UtcDateTime {
    UtcDateTime::from_millis(date.timestamp() * 1000 + i64::from(date.microsecond()) / 1000)
}

impl Type for DateType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        Self::to_database(value, Self::get_date_time)
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        Self::get_date_time(value)
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_php_value(value)
    }

    fn next_version(&self, _current: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(DateTime::object(DateTimeImmutable::now(
            date_default_timezone_get(),
        ))))
    }
}

impl DateImmutableType {
    /// `DateImmutableType::getDateTime($value)`: a `DateTime` becomes a
    /// `DateTimeImmutable` (`createFromMutable()`).
    pub fn get_date_time(value: &Value) -> Result<Value, Thrown> {
        let date = DateType::get_date_time(value)?;
        if let Some(object) = date.as_object()
            && let Some(mutable) = object.downcast_ref::<DateTime>()
        {
            return Ok(mutable.get().object());
        }
        Ok(date)
    }
}

impl Type for DateImmutableType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        DateType::to_database(value, Self::get_date_time)
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        Self::get_date_time(value)
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_php_value(value)
    }

    fn next_version(&self, _current: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(
            DateTimeImmutable::now(date_default_timezone_get()).object()
        ))
    }
}

impl Type for KeyType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        Ok(if value.is_truthy() {
            MaxKey.object()
        } else {
            MinKey.object()
        })
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        let max = value
            .as_object()
            .is_some_and(|o| o.downcast_ref::<MaxKey>().is_some());
        Ok(Value::Int(i64::from(max)))
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_php_value(value)
    }
}

impl Type for TimestampType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null()
            || value
                .as_object()
                .is_some_and(|o| o.downcast_ref::<Timestamp>().is_some())
        {
            return Ok(value.clone());
        }
        Ok(Timestamp::new(0, numeric::int_cast(value))?.object())
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if let Some(timestamp) = value
            .as_object()
            .and_then(|o| o.downcast_ref::<Timestamp>())
        {
            return Ok(Value::Int(i64::from(timestamp.timestamp())));
        }
        if value.is_null() {
            return Ok(Value::Null);
        }
        string_cast(value)
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_php_value(value)
    }
}

/// `BinDataType` and its subclasses: one binary subtype each.
#[derive(Debug, Clone, Copy)]
pub struct BinDataType {
    class: &'static str,
    bin_data_type: u8,
}

impl BinDataType {
    /// The type of a subtype (`$binDataType`).
    pub const fn new(class: &'static str, bin_data_type: u8) -> Self {
        Self {
            class,
            bin_data_type,
        }
    }
}

impl Type for BinDataType {
    fn class(&self) -> &str {
        self.class
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        let subtype = i64::from(self.bin_data_type);
        match value.as_object().and_then(|o| o.downcast_ref::<Binary>()) {
            None => {
                let data = ops::to_string(value)?;
                Ok(Binary::new(data, subtype)?.object())
            }
            Some(binary) if binary.subtype() != self.bin_data_type => {
                Ok(Binary::new(binary.data().clone(), subtype)?.object())
            }
            Some(_) => Ok(value.clone()),
        }
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        Ok(value
            .as_object()
            .and_then(|o| o.downcast_ref::<Binary>())
            .map_or_else(|| value.clone(), |b| Value::String(b.data().clone())))
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        self.convert_to_php_value(value)
    }
}

impl Type for HashType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        match value {
            Value::Null => Ok(Value::Null),
            Value::Array(array) => Ok(StdClass::object(array.clone())),
            other => Err(mongodb_exception::invalid_value_for_type(
                "Hash",
                &["array", "null"],
                other,
            )),
        }
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        Ok(Value::Array(object::to_array(value)))
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(Value::Array(object::to_array(value)))
    }
}

/// `array_values($value)`.
fn array_values(value: &Value) -> Value {
    match value {
        Value::Array(array) => Value::Array(PhpArray::list(array.values().cloned())),
        other => other.clone(),
    }
}

impl Type for CollectionType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        match value {
            Value::Null => Ok(Value::Null),
            Value::Array(_) => Ok(array_values(value)),
            other => Err(mongodb_exception::invalid_value_for_type(
                "Collection",
                &["array", "null"],
                other,
            )),
        }
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(array_values(value))
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(array_values(value))
    }
}

impl Type for ObjectIdType {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn convert_to_database_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() || object_id_of(value).is_some() {
            return Ok(value.clone());
        }
        let text = ops::to_string(value)?;
        Ok(ObjectId::parse(text.as_bytes())?.object())
    }

    fn convert_to_php_value(&self, value: &Value) -> Result<Value, Thrown> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        string_cast(value)
    }

    fn closure_to_php(&self, value: &Value) -> Result<Value, Thrown> {
        string_cast(value)
    }

    fn next_version(&self, _current: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(ObjectId::generate().object()))
    }
}

/// A type instance as the registry holds it.
pub type TypeRef = Arc<dyn Type>;

fn builtin(name: &str) -> Option<TypeRef> {
    let bin = |class: &'static str, subtype: u8| -> TypeRef {
        Arc::new(BinDataType::new(class, subtype))
    };
    Some(match name {
        ID => Arc::new(IdType),
        INTID => Arc::new(IntIdType),
        CUSTOMID => Arc::new(CustomIdType),
        BOOL | BOOLEAN => Arc::new(BooleanType),
        INT | INTEGER => Arc::new(IntType),
        INT64 => Arc::new(Int64Type),
        FLOAT => Arc::new(FloatType),
        STRING => Arc::new(StringType),
        DATE => Arc::new(DateType),
        DATE_IMMUTABLE => Arc::new(DateImmutableType),
        KEY => Arc::new(KeyType),
        TIMESTAMP => Arc::new(TimestampType),
        BINDATA => bin(
            "Doctrine\\ODM\\MongoDB\\Types\\BinDataType",
            Binary::TYPE_GENERIC,
        ),
        BINDATAFUNC => bin(
            "Doctrine\\ODM\\MongoDB\\Types\\BinDataFuncType",
            Binary::TYPE_FUNCTION,
        ),
        BINDATABYTEARRAY => bin(
            "Doctrine\\ODM\\MongoDB\\Types\\BinDataByteArrayType",
            Binary::TYPE_OLD_BINARY,
        ),
        BINDATAUUID => bin(
            "Doctrine\\ODM\\MongoDB\\Types\\BinDataUUIDType",
            Binary::TYPE_OLD_UUID,
        ),
        BINDATAUUIDRFC4122 => bin(
            "Doctrine\\ODM\\MongoDB\\Types\\BinDataUUIDRFC4122Type",
            Binary::TYPE_UUID,
        ),
        BINDATAMD5 => bin(
            "Doctrine\\ODM\\MongoDB\\Types\\BinDataMD5Type",
            Binary::TYPE_MD5,
        ),
        BINDATACUSTOM => bin(
            "Doctrine\\ODM\\MongoDB\\Types\\BinDataCustomType",
            Binary::TYPE_USER_DEFINED,
        ),
        HASH => Arc::new(HashType),
        COLLECTION => Arc::new(CollectionType),
        OBJECTID => Arc::new(ObjectIdType),
        RAW => Arc::new(RawType),
        DECIMAL128 => Arc::new(Decimal128Type),
        UUID => Arc::new(BinaryUuidType),
        VECTOR_FLOAT32 => Arc::new(VectorFieldType::FLOAT32),
        VECTOR_INT8 => Arc::new(VectorFieldType::INT8),
        VECTOR_PACKED_BIT => Arc::new(VectorFieldType::PACKED_BIT),
        _ => return None,
    })
}

const BUILTIN_NAMES: [&str; 30] = [
    ID,
    INTID,
    CUSTOMID,
    BOOL,
    BOOLEAN,
    INT,
    INTEGER,
    INT64,
    FLOAT,
    STRING,
    DATE,
    DATE_IMMUTABLE,
    KEY,
    TIMESTAMP,
    BINDATA,
    BINDATAFUNC,
    BINDATABYTEARRAY,
    BINDATAUUID,
    BINDATAUUIDRFC4122,
    BINDATAMD5,
    BINDATACUSTOM,
    HASH,
    COLLECTION,
    OBJECTID,
    RAW,
    DECIMAL128,
    UUID,
    VECTOR_FLOAT32,
    VECTOR_INT8,
    VECTOR_PACKED_BIT,
];

/// `Type::$typesMap` with `Type::$typeObjects`: one instance per name.
static TYPES: LazyLock<RwLock<Vec<(String, TypeRef)>>> =
    LazyLock::new(|| RwLock::new(default_types()));

fn default_types() -> Vec<(String, TypeRef)> {
    BUILTIN_NAMES
        .iter()
        .filter_map(|name| builtin(name).map(|t| ((*name).to_owned(), t)))
        .collect()
}

/// `Type::getType($type)`: `InvalidTypeException` for an unknown name.
pub fn get_type(name: &str) -> Result<TypeRef, Thrown> {
    TYPES
        .read()
        .ignore_poison()
        .iter()
        .find(|(known, _)| known == name)
        .map(|(_, t)| Arc::clone(t))
        .ok_or_else(|| {
            mongodb_exception::register_classes();
            Thrown::new(
                INVALID_TYPE_EXCEPTION,
                format!("Invalid type specified: \"{name}\""),
                0,
            )
        })
}

/// `Type::hasType($name)`.
pub fn has_type(name: &str) -> bool {
    TYPES
        .read()
        .ignore_poison()
        .iter()
        .any(|(known, _)| known == name)
}

/// `Type::registerType($name, $class)`: adds or replaces a type.
pub fn register_type(name: &str, type_object: TypeRef) {
    let mut types = TYPES.write().ignore_poison();
    if let Some(slot) = types.iter_mut().find(|(known, _)| known == name) {
        slot.1 = type_object;
    } else {
        types.push((name.to_owned(), type_object));
    }
}

/// `Type::addType($name, $class)`: `MappingException::typeExists()` for a
/// known name.
pub fn add_type(name: &str, type_object: TypeRef) -> Result<(), Thrown> {
    if has_type(name) {
        return Err(mapping_exception::type_exists(name));
    }
    register_type(name, type_object);
    Ok(())
}

/// `Type::overrideType($name, $class)`: `MappingException::typeNotFound()`
/// for an unknown name.
pub fn override_type(name: &str, type_object: TypeRef) -> Result<(), Thrown> {
    if !has_type(name) {
        return Err(mapping_exception::type_not_found(name));
    }
    register_type(name, type_object);
    Ok(())
}

/// `Type::$typesMap` with its default value: forgets the registered types.
pub fn reset_types() {
    *TYPES.write().ignore_poison() = default_types();
}

/// `Type::getTypesMap()`: the names and the classes.
pub fn get_types_map() -> Vec<(String, String)> {
    TYPES
        .read()
        .ignore_poison()
        .iter()
        .map(|(name, t)| (name.clone(), t.class().to_owned()))
        .collect()
}

/// `Type::getTypeFromPHPVariable($variable)`.
pub fn get_type_from_php_variable(variable: &Value) -> Option<TypeRef> {
    match variable {
        Value::Object(object) => type_from_object(object),
        Value::Int(_) => get_type(INT).ok(),
        Value::Bool(_) => get_type(BOOL).ok(),
        Value::Float(_) => get_type(FLOAT).ok(),
        Value::String(_) => get_type(STRING).ok(),
        _ => None,
    }
}

fn type_from_object(object: &Object) -> Option<TypeRef> {
    if object.downcast_ref::<DateTimeImmutable>().is_some() {
        return get_type(DATE_IMMUTABLE).ok();
    }
    if object.instance_of("DateTimeInterface") {
        return get_type(DATE).ok();
    }
    if object.instance_of("Symfony\\Component\\Uid\\Uuid") {
        return get_type(UUID).ok();
    }
    get_type(object.class()).ok()
}

/// `Type::convertPHPToDatabaseValue($value)`.
pub fn convert_php_to_database_value(value: &Value) -> Result<Value, Thrown> {
    get_type_from_php_variable(value)
        .map_or_else(|| Ok(value.clone()), |t| t.convert_to_database_value(value))
}

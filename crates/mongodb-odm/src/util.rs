//! Reading PHP mapping arrays (`$mapping['name']`, `isset(...)`,
//! `! empty(...)`) and other small PHP helpers the ODM uses everywhere.
//!
//! Upstream: none

use std::ptr;

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, PhpString, Thrown, Value, ops, value};

/// `$array[$key] ?? null`.
pub fn get(array: &PhpArray, key: &str) -> Value {
    array.get(&Key::from(key)).cloned().unwrap_or_default()
}

/// `isset($array[$key])`: the key exists and its value is not `null`.
pub fn isset(array: &PhpArray, key: &str) -> bool {
    array.get(&Key::from(key)).is_some_and(|v| !v.is_null())
}

/// `isset($array[$key])` for any key.
pub fn isset_key(array: &PhpArray, key: &Key) -> bool {
    array.get(key).is_some_and(|v| !v.is_null())
}

/// `! empty($array[$key])`.
pub fn not_empty(array: &PhpArray, key: &str) -> bool {
    array.get(&Key::from(key)).is_some_and(Value::is_truthy)
}

/// `$array[$key]` as a string, when it is one.
pub fn string(array: &PhpArray, key: &str) -> Option<String> {
    match array.get(&Key::from(key)) {
        Some(Value::String(s)) => Some(s.to_string_lossy().into_owned()),
        _ => None,
    }
}

/// `$array[$key]` as an array, or `[]`.
pub fn array(array: &PhpArray, key: &str) -> PhpArray {
    match array.get(&Key::from(key)) {
        Some(Value::Array(a)) => a.clone(),
        _ => PhpArray::new(),
    }
}

/// `$array[$key]` as an integer, when it is one.
pub fn int(array: &PhpArray, key: &str) -> Option<i64> {
    match array.get(&Key::from(key)) {
        Some(Value::Int(i)) => Some(*i),
        _ => None,
    }
}

/// `$array[$key] === true`.
pub fn is_true(array: &PhpArray, key: &str) -> bool {
    matches!(array.get(&Key::from(key)), Some(Value::Bool(true)))
}

/// `array_key_exists($key, $array)`.
pub fn has(array: &PhpArray, key: &str) -> bool {
    array.contains_key(&Key::from(key))
}

/// A key as a PHP string (`(string) $key`).
pub fn key_string(key: &Key) -> String {
    match key {
        Key::Int(i) => i.to_string(),
        Key::Str(s) => s.to_string_lossy().into_owned(),
    }
}

/// `(string) $value`; PHP's `Error` for a value that has no string form.
pub fn to_string(value: &Value) -> Result<PhpString, Thrown> {
    ops::to_string(value)
}

/// `$a === $b` for objects: the same instance.
pub fn same(a: &Object, b: &Object) -> bool {
    value::same_object(a, b)
}

/// `spl_object_id($object)`: unique among the objects alive at once.
pub fn object_id(object: &Object) -> usize {
    ptr::from_ref::<dyn PhpObject>(&**object)
        .cast::<()>()
        .addr()
}

/// `gettype($value)`.
pub const fn gettype(value: &Value) -> &'static str {
    match value {
        Value::Null => "NULL",
        Value::Bool(_) => "boolean",
        Value::Int(_) => "integer",
        Value::Float(_) => "double",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
        Value::Resource(_) => "resource",
    }
}

/// `is_scalar($value)`.
pub const fn is_scalar(value: &Value) -> bool {
    matches!(
        value,
        Value::Bool(_) | Value::Int(_) | Value::Float(_) | Value::String(_)
    )
}

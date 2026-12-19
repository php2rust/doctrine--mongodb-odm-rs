//! Upstream: doctrine/mongodb-odm tests/Tests/Types/DateImmutableTypeTest.php

use std::sync::Arc;

use php_value::compare::loose_equals;
use php_value::datetime::{DateTime, DateTimeImmutable, TimeZone};
use php_value::object::StdClass;
use php_value::{PhpArray, Value, date_create};
use php2rust_doctrine_mongodb_odm::types::{self, DateImmutableType};
use php2rust_mongodb::ext_mongodb::bson::UtcDateTime;

use crate::types::dates::{
    assert_utc, create_from_format, format_u, provide_database_to_php_values, strtotime,
};

#[test]
fn testGetDateTime() {
    let timestamp = Value::Float(100_000_000.001);
    let date_time = DateImmutableType::get_date_time(&timestamp).unwrap();
    assert!(loose_equals(
        &timestamp,
        &Value::from(format_u(&date_time).as_str())
    ));

    let mongo_date = UtcDateTime::from_millis(100_000_000_001).object();
    let date_time = DateImmutableType::get_date_time(&mongo_date).unwrap();
    assert!(loose_equals(
        &timestamp,
        &Value::from(format_u(&date_time).as_str())
    ));
}

#[test]
fn testConvertToDatabaseValue() {
    let ty = types::get_type(types::DATE_IMMUTABLE).unwrap();
    assert!(
        ty.convert_to_database_value(&Value::Null)
            .unwrap()
            .is_null(),
        "null is not converted"
    );

    let mongo_date = UtcDateTime::now().object();
    let converted = ty.convert_to_database_value(&mongo_date).unwrap();
    assert!(
        matches!((&mongo_date, &converted), (Value::Object(a), Value::Object(b)) if Arc::ptr_eq(a, b)),
        "MongoDate objects are not converted"
    );

    let timestamp = 100_000_000.123;
    let date_time = create_from_format("U.u", "100000000.123").object();
    let mongo_date = UtcDateTime::from_millis(100_000_000_123).object();
    assert_utc(
        &mongo_date,
        &ty.convert_to_database_value(&date_time).unwrap(),
    );
    assert_utc(
        &mongo_date,
        &ty.convert_to_database_value(&Value::Float(timestamp))
            .unwrap(),
    );
    assert_utc(
        &mongo_date,
        &ty.convert_to_database_value(&Value::from("100000000.123"))
            .unwrap(),
    );
    assert_utc(
        &mongo_date,
        &ty.convert_to_database_value(&mongo_date).unwrap(),
    );
    assert!(
        ty.convert_to_database_value(&Value::Null)
            .unwrap()
            .is_null(),
        "null are converted to null"
    );
}

#[test]
fn testConvertDateTime() {
    let ty = types::get_type(types::DATE).unwrap();
    let mongo_date = UtcDateTime::from_millis(100_000_000_123).object();
    let date = DateTime::object(create_from_format("U.u", "100000000.123"));
    assert_utc(&mongo_date, &ty.convert_to_database_value(&date).unwrap());
}

#[test]
fn testConvertOldDate() {
    let ty = types::get_type(types::DATE_IMMUTABLE).unwrap();
    let utc = TimeZone::identifier("UTC").unwrap();
    let date = date_create::date_create(b"1900-01-01 00:00:00.123", Some(utc))
        .unwrap()
        .unwrap();
    let date = date.object();
    let timestamp = Value::from("-2208988800.123");
    assert_utc(
        &ty.convert_to_database_value(&timestamp).unwrap(),
        &ty.convert_to_database_value(&date).unwrap(),
    );
}

#[test]
fn testConvertToDatabaseValueWithInvalidValues() {
    let ty = types::get_type(types::DATE_IMMUTABLE).unwrap();
    let cases = [
        ("array", Value::Array(PhpArray::new())),
        ("string", Value::from("whatever")),
        ("bool", Value::Bool(false)),
        ("object", StdClass::object(PhpArray::new())),
        ("invalid string", Value::from("foo")),
    ];
    for (case, value) in cases {
        let error = ty.convert_to_database_value(&value).expect_err(case);
        assert_eq!("InvalidArgumentException", error.class, "{case}");
    }
}

#[test]
fn testConvertToPHPValue() {
    let ty = types::get_type(types::DATE_IMMUTABLE).unwrap();
    for (input, output) in provide_database_to_php_values(DateTimeImmutable::object) {
        let result = ty.convert_to_php_value(&input).unwrap();
        assert_eq!("DateTimeImmutable", result.as_object().unwrap().class());
        assert_eq!(format_u(&output), format_u(&result));
    }
}

#[test]
fn testConvertToPHPValueDoesNotConvertNull() {
    let ty = types::get_type(types::DATE_IMMUTABLE).unwrap();
    assert!(ty.convert_to_php_value(&Value::Null).unwrap().is_null());
}

#[test]
fn testClosureToPHP() {
    let ty = types::get_type(types::DATE_IMMUTABLE).unwrap();
    for (input, output) in provide_database_to_php_values(DateTimeImmutable::object) {
        let result = ty.closure_to_php(&input).unwrap();
        assert_eq!("DateTimeImmutable", result.as_object().unwrap().class());
        assert_eq!(format_u(&output), format_u(&result));
    }
}

#[test]
fn test32bit1900Date() {
    // PHP_INT_SIZE is 8 here: upstream skips this test on 64-bit
    // platforms.
    eprintln!("skipped: Platform is not 32-bit");
}

#[test]
fn test64bit1900Date() {
    let ty = types::get_type(types::DATE_IMMUTABLE).unwrap();
    let result = ty
        .convert_to_database_value(&Value::from("1900-01-01"))
        .unwrap();
    assert!(
        result
            .as_object()
            .is_some_and(|o| o.downcast_ref::<UtcDateTime>().is_some())
    );
    assert_utc(
        &UtcDateTime::from_millis(strtotime("1900-01-01") * 1000).object(),
        &result,
    );
}

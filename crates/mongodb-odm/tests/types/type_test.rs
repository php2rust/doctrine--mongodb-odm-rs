//! Upstream: doctrine/mongodb-odm tests/Tests/Types/TypeTest.php
//!
//! `testConversion`, `testConversionWithClosureToPHP` and
//! `testConversionIsIdempotent` are pending: their providers have
//! `decimal128` and `uuid` cases, types that are not ported. The tests
//! without the `test` prefix here run the other cases.

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::datetime::{
    DateTime, DateTimeImmutable, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::types;
use php2rs_doctrine_persistence::php_reflection::ClassInfo;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::{
    Binary, Int64, MaxKey, MinKey, ObjectId, Timestamp, UtcDateTime,
};

use crate::support::{declare_class_info, new_object, thrown};

/// `(new class () {})::class`.
const ANONYMOUS_CLASS: &str = "class@anonymous\0/TypeTest.php:196$0";

fn now() -> i64 {
    DateTimeImmutable::now(date_default_timezone_get()).timestamp()
}

fn object_id(hex: &str) -> Value {
    ObjectId::parse(hex.as_bytes())
        .expect("a valid ObjectId")
        .object()
}

fn binary(data: &str, subtype: u8) -> Value {
    Binary::new(data, i64::from(subtype))
        .expect("a valid binary")
        .object()
}

fn md5_odm() -> String {
    // md5('ODM').
    "d7cf0c3c3a67a8a6f51bfd5635557b10".to_owned()
}

/// `provideTypes()`.
#[expect(
    clippy::too_many_lines,
    reason = "the data provider of the upstream test"
)]
fn provide_types() -> Vec<(&'static str, &'static str, Value, Option<Value>)> {
    let t = now();
    vec![
        (
            "id",
            types::ID,
            Value::from("507f1f77bcf86cd799439011"),
            Some(object_id("507f1f77bcf86cd799439011")),
        ),
        ("intId", types::INTID, Value::Int(1), None),
        (
            "customId",
            types::CUSTOMID,
            StdClass::object(php_array! { "foo" => "bar" }),
            None,
        ),
        ("bool", types::BOOL, Value::Bool(true), None),
        ("boolean", types::BOOLEAN, Value::Bool(false), None),
        ("int", types::INT, Value::Int(69), None),
        ("integer", types::INTEGER, Value::Int(42), None),
        (
            "int64",
            types::INT64,
            Value::Int(100),
            Some(Int64::new(100).object()),
        ),
        ("float", types::FLOAT, Value::Float(3.14), None),
        ("string", types::STRING, Value::from("ohai"), None),
        ("minKey", types::KEY, Value::Int(0), Some(MinKey.object())),
        ("maxKey", types::KEY, Value::Int(1), Some(MaxKey.object())),
        (
            "timestamp",
            types::TIMESTAMP,
            Value::Int(t),
            Some(Timestamp::new(0, t).expect("a timestamp").object()),
        ),
        (
            "binData",
            types::BINDATA,
            Value::from("foobarbaz"),
            Some(binary("foobarbaz", Binary::TYPE_GENERIC)),
        ),
        (
            "binDataFunc",
            types::BINDATAFUNC,
            Value::from("foobarbaz"),
            Some(binary("foobarbaz", Binary::TYPE_FUNCTION)),
        ),
        (
            "binDataByteArray",
            types::BINDATABYTEARRAY,
            Value::from("foobarbaz"),
            Some(binary("foobarbaz", Binary::TYPE_OLD_BINARY)),
        ),
        (
            "binDataUuid",
            types::BINDATAUUID,
            Value::from("testtesttesttest"),
            Some(binary("testtesttesttest", Binary::TYPE_OLD_UUID)),
        ),
        (
            "binDataUuidRFC4122",
            types::BINDATAUUIDRFC4122,
            Value::from("a".repeat(16).as_str()),
            Some(binary(&"a".repeat(16), Binary::TYPE_UUID)),
        ),
        (
            "binDataMD5",
            types::BINDATAMD5,
            Value::from(md5_odm().as_str()),
            Some(binary(&md5_odm(), Binary::TYPE_MD5)),
        ),
        (
            "binDataCustom",
            types::BINDATACUSTOM,
            Value::from("foobarbaz"),
            Some(binary("foobarbaz", Binary::TYPE_USER_DEFINED)),
        ),
        (
            "hash",
            types::HASH,
            Value::Array(php_array! { "foo" => "bar" }),
            Some(StdClass::object(php_array! { "foo" => "bar" })),
        ),
        (
            "collection",
            types::COLLECTION,
            Value::Array(PhpArray::list(["foo".into(), "bar".into()])),
            None,
        ),
        (
            "objectId",
            types::OBJECTID,
            Value::from("507f1f77bcf86cd799439011"),
            Some(object_id("507f1f77bcf86cd799439011")),
        ),
        (
            "raw",
            types::RAW,
            StdClass::object(php_array! { "foo" => "bar" }),
            None,
        ),
    ]
}

/// `assertSameTypeAndValue()`.
fn assert_same_type_and_value(case: &str, expected: &Value, actual: &Value) {
    assert_eq!(expected.debug_type(), actual.debug_type(), "{case}");
    assert!(
        loose_equals(expected, actual),
        "{case}: {expected:?} != {actual:?}"
    );
}

#[test]
fn conversion() {
    for (case, type_name, php_value, bson_value) in provide_types() {
        let bson_value = bson_value.unwrap_or_else(|| php_value.clone());
        let ty = types::get_type(type_name).unwrap();
        assert_same_type_and_value(
            case,
            &php_value,
            &ty.convert_to_php_value(&bson_value).unwrap(),
        );
        assert_same_type_and_value(
            case,
            &bson_value,
            &ty.convert_to_database_value(&php_value).unwrap(),
        );
    }
}

#[test]
fn conversion_with_closure_to_php() {
    for (case, type_name, expected, value) in provide_types() {
        let value = value.unwrap_or_else(|| expected.clone());
        let ty = types::get_type(type_name).unwrap();
        assert_same_type_and_value(case, &expected, &ty.closure_to_php(&value).unwrap());
    }
}

#[test]
fn conversion_is_idempotent() {
    let t = now();
    let cases: Vec<(&str, Value)> = vec![
        (types::ID, ObjectId::generate().object()),
        (types::DATE, UtcDateTime::now().object()),
        (types::DATE_IMMUTABLE, UtcDateTime::now().object()),
        (types::INT64, Int64::new(100).object()),
        (types::TIMESTAMP, Timestamp::new(0, t).unwrap().object()),
        (types::BINDATA, binary("foobarbaz", Binary::TYPE_GENERIC)),
        (
            types::BINDATAFUNC,
            binary("foobarbaz", Binary::TYPE_FUNCTION),
        ),
        (
            types::BINDATABYTEARRAY,
            binary("foobarbaz", Binary::TYPE_OLD_BINARY),
        ),
        (
            types::BINDATAUUID,
            binary("testtesttesttest", Binary::TYPE_OLD_UUID),
        ),
        (
            types::BINDATAUUIDRFC4122,
            binary(&"a".repeat(16), Binary::TYPE_UUID),
        ),
        (types::BINDATAMD5, binary(&md5_odm(), Binary::TYPE_MD5)),
        (
            types::BINDATACUSTOM,
            binary("foobarbaz", Binary::TYPE_USER_DEFINED),
        ),
        (types::OBJECTID, ObjectId::generate().object()),
    ];
    for (type_name, test) in cases {
        let ty = types::get_type(type_name).unwrap();
        assert_same_type_and_value(
            type_name,
            &test,
            &ty.convert_to_database_value(&test).unwrap(),
        );
    }
}

/// The date with its microseconds cut to milliseconds.
const fn milliseconds(date: &DateTimeImmutable) -> (i64, u32) {
    (date.timestamp(), date.microsecond() / 1000 * 1000)
}

fn date_parts(value: &Value) -> (String, i64, u32) {
    let object = value.as_object().expect("a date object");
    let date = types::date_of(&**object).expect("a date");
    (
        object.class().to_owned(),
        date.timestamp(),
        date.microsecond(),
    )
}

#[test]
fn testConvertDatePreservesMilliseconds() {
    let date = DateTimeImmutable::now(date_default_timezone_get());
    let expected = milliseconds(&date);
    let ty = types::get_type(types::DATE).unwrap();
    let converted = ty
        .convert_to_php_value(
            &ty.convert_to_database_value(&DateTime::object(date))
                .unwrap(),
        )
        .unwrap();
    assert_eq!(
        ("DateTime".to_owned(), expected.0, expected.1),
        date_parts(&converted)
    );
}

#[test]
fn testConvertDateImmutablePreservesMilliseconds() {
    let date = DateTimeImmutable::now(date_default_timezone_get());
    let expected = milliseconds(&date);
    let ty = types::get_type(types::DATE_IMMUTABLE).unwrap();
    let converted = ty
        .convert_to_php_value(&ty.convert_to_database_value(&date.object()).unwrap())
        .unwrap();
    assert_eq!(
        ("DateTimeImmutable".to_owned(), expected.0, expected.1),
        date_parts(&converted)
    );
}

#[test]
fn testConvertImmutableDate() {
    let date = DateTimeImmutable::now(date_default_timezone_get()).object();
    let converted = types::convert_php_to_database_value(&date).unwrap();
    assert!(
        converted
            .as_object()
            .is_some_and(|o| o.downcast_ref::<UtcDateTime>().is_some())
    );
}

#[test]
fn testGetTypeFromPHPVariable() {
    declare_class_info(ClassInfo::anonymous(ANONYMOUS_CLASS));
    let cases: Vec<(&str, Option<&str>, Value)> = vec![
        ("null", None, Value::Null),
        ("bool", Some(types::BOOL), Value::Bool(true)),
        ("int", Some(types::INT), Value::Int(1)),
        ("float", Some(types::FLOAT), Value::Float(3.14)),
        ("string", Some(types::STRING), Value::from("ohai")),
        (
            "DateTime",
            Some(types::DATE),
            DateTime::object(DateTimeImmutable::now(date_default_timezone_get())),
        ),
        (
            "DateTimeImmutable",
            Some(types::DATE_IMMUTABLE),
            DateTimeImmutable::now(date_default_timezone_get()).object(),
        ),
        (
            "unknown object",
            None,
            Value::Object(new_object(ANONYMOUS_CLASS)),
        ),
    ];
    for (case, expected, variable) in cases {
        let ty = types::get_type_from_php_variable(&variable);
        match expected {
            None => assert!(ty.is_none(), "{case}"),
            Some(expected) => {
                let ty = ty.unwrap_or_else(|| panic!("{case}: Type is null"));
                assert_eq!(
                    types::get_type(expected).unwrap().class(),
                    ty.class(),
                    "{case}"
                );
            }
        }
    }
}

#[test]
fn testInvalidType() {
    let (class, message) = thrown(types::get_type("foo"));
    assert_eq!("Doctrine\\ODM\\MongoDB\\Types\\InvalidTypeException", class);
    assert_eq!("Invalid type specified: \"foo\"", message);
}

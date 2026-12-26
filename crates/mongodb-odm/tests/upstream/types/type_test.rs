//! Upstream: doctrine/mongodb-odm tests/Tests/Types/TypeTest.php

use crate::php::*;

const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const TYPE_ID: &str = "id";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const TYPE_INTID: &str = "int_id";
const TYPE_CUSTOMID: &str = "custom_id";
const TYPE_BOOL: &str = "bool";
const TYPE_BOOLEAN: &str = "boolean";
const TYPE_INT: &str = "int";
const TYPE_INTEGER: &str = "integer";
const TYPE_INT64: &str = "int64";
const INT64: &str = "MongoDB\\BSON\\Int64";
const TYPE_FLOAT: &str = "float";
const TYPE_STRING: &str = "string";
const TYPE_KEY: &str = "key";
const MIN_KEY: &str = "MongoDB\\BSON\\MinKey";
const MAX_KEY: &str = "MongoDB\\BSON\\MaxKey";
const TYPE_TIMESTAMP: &str = "timestamp";
const TIMESTAMP: &str = "MongoDB\\BSON\\Timestamp";
const TYPE_BINDATA: &str = "bin";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const BINARY_TYPE_GENERIC: i64 = 0;
const TYPE_BINDATAFUNC: &str = "bin_func";
const BINARY_TYPE_FUNCTION: i64 = 1;
const TYPE_BINDATABYTEARRAY: &str = "bin_bytearray";
const BINARY_TYPE_OLD_BINARY: i64 = 2;
const TYPE_BINDATAUUID: &str = "bin_uuid";
const BINARY_TYPE_OLD_UUID: i64 = 3;
const TYPE_BINDATAUUIDRFC4122: &str = "bin_uuid_rfc4122";
const BINARY_TYPE_UUID: i64 = 4;
const TYPE_BINDATAMD5: &str = "bin_md5";
const BINARY_TYPE_MD5: i64 = 5;
const TYPE_BINDATACUSTOM: &str = "bin_custom";
const BINARY_TYPE_USER_DEFINED: i64 = 128;
const TYPE_HASH: &str = "hash";
const TYPE_COLLECTION: &str = "collection";
const TYPE_OBJECTID: &str = "object_id";
const TYPE_RAW: &str = "raw";
const TYPE_DECIMAL128: &str = "decimal128";
const DECIMAL128: &str = "MongoDB\\BSON\\Decimal128";
const TYPE_UUID: &str = "uuid";
const UUID_V4: &str = "Symfony\\Component\\Uid\\UuidV4";
const TYPE_DATE: &str = "date";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const TYPE_DATE_IMMUTABLE: &str = "date_immutable";
const DATE_TIME: &str = "DateTime";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const ANONYMOUS170: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Types\\TypeTest\\Anonymous170";
const INVALID_TYPE_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Types\\InvalidTypeException";

/// The classes of the file.
pub fn declare() {
    class(ANONYMOUS170).declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Types\\TypeTest",
    ..TestClass::BASE
};

#[test]
fn testConversion() {
    run_with(&TEST, "testConversion", &[provideTypes], |this, a| {
        let type_name = param(a, 0);
        let php_value = param(a, 1);
        let mut bson_value = param(a, 2);
        if bson_value.is_null() {
            bson_value = php_value.clone();
        }
        let type_value = call_static(TYPE, "getType", args![type_name])?;

        assertSameTypeAndValue(
            this,
            args![
                php_value,
                type_value.call("convertToPHPValue", args![bson_value])?
            ],
        )?;
        assertSameTypeAndValue(
            this,
            args![
                bson_value,
                type_value.call("convertToDatabaseValue", args![php_value])?
            ],
        )?;
        Ok(())
    });
}

fn provideTypes(_: &Case, _: &[Value]) -> R {
    let mut t = Value::Null;
    Ok(
        array! { "id" => array![TYPE_ID, "507f1f77bcf86cd799439011", new(OBJECT_ID, args!["507f1f77bcf86cd799439011"])?], "intId" => array![TYPE_INTID, 1], "customId" => array![TYPE_CUSTOMID, cast_object(array! { "foo" => "bar" })], "bool" => array![TYPE_BOOL, true], "boolean" => array![TYPE_BOOLEAN, false], "int" => array![TYPE_INT, 69], "integer" => array![TYPE_INTEGER, 42], "int64" => array![TYPE_INT64, 100, new(INT64, args![100])?], "float" => array![TYPE_FLOAT, 3.14], "string" => array![TYPE_STRING, "ohai"], "minKey" => array![TYPE_KEY, 0, new(MIN_KEY, &[])?], "maxKey" => array![TYPE_KEY, 1, new(MAX_KEY, &[])?], "timestamp" => array![TYPE_TIMESTAMP, { t = time(&[])?; t.clone() }, new(TIMESTAMP, args![0, t])?], "binData" => array![TYPE_BINDATA, "foobarbaz", new(BINARY, args!["foobarbaz", BINARY_TYPE_GENERIC])?], "binDataFunc" => array![TYPE_BINDATAFUNC, "foobarbaz", new(BINARY, args!["foobarbaz", BINARY_TYPE_FUNCTION])?], "binDataByteArray" => array![TYPE_BINDATABYTEARRAY, "foobarbaz", new(BINARY, args!["foobarbaz", BINARY_TYPE_OLD_BINARY])?], "binDataUuid" => array![TYPE_BINDATAUUID, "testtesttesttest", new(BINARY, args!["testtesttesttest", BINARY_TYPE_OLD_UUID])?], "binDataUuidRFC4122" => array![TYPE_BINDATAUUIDRFC4122, str_repeat(args!["a", 16])?, new(BINARY, args![str_repeat(args!["a", 16])?, BINARY_TYPE_UUID])?], "binDataMD5" => array![TYPE_BINDATAMD5, md5(args!["ODM"])?, new(BINARY, args![md5(args!["ODM"])?, BINARY_TYPE_MD5])?], "binDataCustom" => array![TYPE_BINDATACUSTOM, "foobarbaz", new(BINARY, args!["foobarbaz", BINARY_TYPE_USER_DEFINED])?], "hash" => array![TYPE_HASH, array! { "foo" => "bar" }, cast_object(array! { "foo" => "bar" })], "collection" => array![TYPE_COLLECTION, array!["foo", "bar"]], "objectId" => array![TYPE_OBJECTID, "507f1f77bcf86cd799439011", new(OBJECT_ID, args!["507f1f77bcf86cd799439011"])?], "raw" => array![TYPE_RAW, cast_object(array! { "foo" => "bar" })], "decimal128" => array![TYPE_DECIMAL128, "4.20", new(DECIMAL128, args!["4.20"])?], "uuid" => array![TYPE_UUID, new(UUID_V4, args!["550e8400-e29b-41d4-a716-446655440000"])?, new(BINARY, args![hex2bin(args!["550e8400e29b41d4a716446655440000"])?, BINARY_TYPE_UUID])?] },
    )
}

#[test]
fn testConversionIsIdempotent() {
    run_with(
        &TEST,
        "testConversionIsIdempotent",
        &[provideTypesForIdempotent],
        |this, a| {
            let type_value = param(a, 0);
            let test = param(a, 1);
            assertSameTypeAndValue(
                this,
                args![
                    test,
                    type_value.call("convertToDatabaseValue", args![test])?
                ],
            )?;
            Ok(())
        },
    );
}

fn provideTypesForIdempotent(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "id" => array![call_static(TYPE, "getType", args![TYPE_ID])?, new(OBJECT_ID, &[])?], "date" => array![call_static(TYPE, "getType", args![TYPE_DATE])?, new(UTC_DATE_TIME, &[])?], "dateImmutable" => array![call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?, new(UTC_DATE_TIME, &[])?], "int64" => array![call_static(TYPE, "getType", args![TYPE_INT64])?, new(INT64, args![100])?], "timestamp" => array![call_static(TYPE, "getType", args![TYPE_TIMESTAMP])?, new(TIMESTAMP, args![0, time(&[])?])?], "binData" => array![call_static(TYPE, "getType", args![TYPE_BINDATA])?, new(BINARY, args!["foobarbaz", BINARY_TYPE_GENERIC])?], "binDataFunc" => array![call_static(TYPE, "getType", args![TYPE_BINDATAFUNC])?, new(BINARY, args!["foobarbaz", BINARY_TYPE_FUNCTION])?], "binDataByteArray" => array![call_static(TYPE, "getType", args![TYPE_BINDATABYTEARRAY])?, new(BINARY, args!["foobarbaz", BINARY_TYPE_OLD_BINARY])?], "binDataUuid" => array![call_static(TYPE, "getType", args![TYPE_BINDATAUUID])?, new(BINARY, args!["testtesttesttest", BINARY_TYPE_OLD_UUID])?], "binDataUuidRFC4122" => array![call_static(TYPE, "getType", args![TYPE_BINDATAUUIDRFC4122])?, new(BINARY, args![str_repeat(args!["a", 16])?, BINARY_TYPE_UUID])?], "binDataMD5" => array![call_static(TYPE, "getType", args![TYPE_BINDATAMD5])?, new(BINARY, args![md5(args!["ODM"])?, BINARY_TYPE_MD5])?], "binDataCustom" => array![call_static(TYPE, "getType", args![TYPE_BINDATACUSTOM])?, new(BINARY, args!["foobarbaz", BINARY_TYPE_USER_DEFINED])?], "objectId" => array![call_static(TYPE, "getType", args![TYPE_OBJECTID])?, new(OBJECT_ID, &[])?], "decimal128" => array![call_static(TYPE, "getType", args![TYPE_DECIMAL128])?, new(DECIMAL128, args!["4.20"])?] },
    )
}

#[test]
fn testConvertDatePreservesMilliseconds() {
    run(&TEST, "testConvertDatePreservesMilliseconds", |_| {
        let date_value = new(DATE_TIME, &[])?;
        let mut expected_date = clone_object(&date_value)?;

        let clean_microseconds = ops::mul(
            &Value::Int(ops::to_int(&date_value.call("format", args!["v"])?)),
            &1000.to_value(),
        )?;
        expected_date = expected_date.call(
            "modify",
            args![format!(
                "{}.{}",
                text(&date_value.call("format", args!["H:i:s"])?),
                text(&str_pad(args![text(&clean_microseconds), 6, "0", 0])?)
            )],
        )?;

        let type_value = call_static(TYPE, "getType", args![TYPE_DATE])?;
        assert_equals(
            &expected_date,
            type_value.call(
                "convertToPHPValue",
                args![type_value.call("convertToDatabaseValue", args![date_value])?],
            )?,
        );
        Ok(())
    });
}

#[test]
fn testConvertDateImmutablePreservesMilliseconds() {
    run(
        &TEST,
        "testConvertDateImmutablePreservesMilliseconds",
        |_| {
            let mut date_value = new(DATE_TIME_IMMUTABLE, &[])?;

            let clean_microseconds = ops::mul(
                &Value::Int(ops::to_int(&date_value.call("format", args!["v"])?)),
                &1000.to_value(),
            )?;
            let expected_date = date_value.call(
                "modify",
                args![format!(
                    "{}.{}",
                    text(&date_value.call("format", args!["H:i:s"])?),
                    text(&str_pad(args![text(&clean_microseconds), 6, "0", 0])?)
                )],
            )?;

            let type_value = call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?;
            assert_equals(
                &expected_date,
                type_value.call(
                    "convertToPHPValue",
                    args![type_value.call("convertToDatabaseValue", args![date_value])?],
                )?,
            );
            Ok(())
        },
    );
}

#[test]
fn testConvertImmutableDate() {
    run(&TEST, "testConvertImmutableDate", |_| {
        let date_value = new(DATE_TIME_IMMUTABLE, args!["now"])?;

        assert_instance_of(
            UTC_DATE_TIME,
            call_static(TYPE, "convertPHPToDatabaseValue", args![date_value])?,
        );
        Ok(())
    });
}

#[test]
fn testGetTypeFromPHPVariable() {
    run_with(
        &TEST,
        "testGetTypeFromPHPVariable",
        &[provideTypeFromPHPVariable],
        |_, a| {
            let expected_type = param(a, 0);
            let variable = param(a, 1);
            let type_value = call_static(TYPE, "getTypeFromPHPVariable", args![variable])?;

            if expected_type.is_null() {
                assert_null(&type_value);
            } else if type_value.is_null() {
                fail(sprintf(args![
                    r#"Type is null, expected "%s""#,
                    get_class(args![expected_type])?
                ])?);
            } else {
                assert_instance_of(&text(&get_class(args![expected_type])?), &type_value);
            }
            Ok(())
        },
    );
}

fn provideTypeFromPHPVariable(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "null" => array![Value::Null, Value::Null], "bool" => array![call_static(TYPE, "getType", args![TYPE_BOOL])?, true], "int" => array![call_static(TYPE, "getType", args![TYPE_INT])?, 1], "float" => array![call_static(TYPE, "getType", args![TYPE_FLOAT])?, 3.14], "string" => array![call_static(TYPE, "getType", args![TYPE_STRING])?, "ohai"], "DateTime" => array![call_static(TYPE, "getType", args![TYPE_DATE])?, new(DATE_TIME, &[])?], "DateTimeImmutable" => array![call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?, new(DATE_TIME_IMMUTABLE, &[])?], "unknown object" => array![Value::Null, new(ANONYMOUS170, &[])?] },
    )
}

#[test]
fn testInvalidType() {
    run(&TEST, "testInvalidType", |_| {
        expect_exception(INVALID_TYPE_EXCEPTION)
            .message(r#"Invalid type specified: "foo""#)
            .thrown_by(|| {
                call_static(TYPE, "getType", args!["foo"])?;
                Ok(())
            })?;
        Ok(())
    });
}

fn assertSameTypeAndValue(_: &Case, a: &[Value]) -> R {
    let expected = param(a, 0);
    let actual = param(a, 1);
    assert_same(
        get_debug_type(args![expected])?,
        get_debug_type(args![actual])?,
    );
    assert_equals(&expected, &actual);
    Ok(Value::Null)
}

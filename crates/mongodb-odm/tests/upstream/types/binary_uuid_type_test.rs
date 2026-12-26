//! Upstream: doctrine/mongodb-odm tests/Tests/Types/BinaryUuidTypeTest.php

use crate::php::*;

const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const TYPE_UUID: &str = "uuid";
const UUID_V4: &str = "Symfony\\Component\\Uid\\UuidV4";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const BINARY_TYPE_UUID: i64 = 4;
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const THROWABLE: &str = "Throwable";
const BINARY_TYPE_GENERIC: i64 = 0;

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Types\\BinaryUuidTypeTest",
    ..TestClass::PLAIN
};

#[test]
fn testConvertToDatabaseValue() {
    run(&TEST, "testConvertToDatabaseValue", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_UUID])?;
        let uuid = new(UUID_V4, &[])?;
        let string_uuid = uuid.call("toRfc4122", &[])?;
        let binary_uuid = new(BINARY, args![uuid.call("toBinary", &[])?, BINARY_TYPE_UUID])?;

        assert_null(type_value.call("convertToDatabaseValue", args![Value::Null])?);
        assert_equals(
            &binary_uuid,
            type_value.call("convertToDatabaseValue", args![uuid])?,
        );
        assert_equals(
            &binary_uuid,
            type_value.call("convertToDatabaseValue", args![string_uuid])?,
        );
        assert_same(
            &binary_uuid,
            type_value.call("convertToDatabaseValue", args![binary_uuid])?,
        );
        Ok(())
    });
}

#[test]
fn testConvertInvalidUuid() {
    run(&TEST, "testConvertInvalidUuid", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_UUID])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
            type_value.call("convertToDatabaseValue", args!["invalid"])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testConvertToPHPValue() {
    run(&TEST, "testConvertToPHPValue", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_UUID])?;
        let uuid = new(UUID_V4, &[])?;
        let binary_uuid = new(BINARY, args![uuid.call("toBinary", &[])?, BINARY_TYPE_UUID])?;

        assert_equals(
            &uuid,
            type_value.call("convertToPHPValue", args![binary_uuid])?,
        );
        assert_same(&uuid, type_value.call("convertToPHPValue", args![uuid])?);
        Ok(())
    });
}

#[test]
fn testConvertInvalidBinaryUuid() {
    run(&TEST, "testConvertInvalidBinaryUuid", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_UUID])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
            type_value.call(
                "convertToPHPValue",
                args![new(BINARY, args!["invalid", BINARY_TYPE_UUID])?],
            )?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testConvertInvalidBinary() {
    run(&TEST, "testConvertInvalidBinary", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_UUID])?;
        expect_exception(THROWABLE).thrown_by(|| {
            type_value.call(
                "convertToPHPValue",
                args![new(BINARY, args!["invalid", BINARY_TYPE_GENERIC])?],
            )?;
            Ok(())
        })?;
        Ok(())
    });
}

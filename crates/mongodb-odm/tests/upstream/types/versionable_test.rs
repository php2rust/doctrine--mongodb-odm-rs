//! Upstream: doctrine/mongodb-odm tests/Tests/Types/VersionableTest.php

use crate::php::*;

const TYPE_INT: &str = "int";
const TYPE_DECIMAL128: &str = "decimal128";
const TYPE_DATE: &str = "date";
const DATE_TIME: &str = "DateTime";
const TYPE_DATE_IMMUTABLE: &str = "date_immutable";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const TYPE_OBJECTID: &str = "object_id";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const VERSIONABLE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Versionable";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Types\\VersionableTest",
    ..TestClass::BASE
};

#[test]
fn testIntNextVersion() {
    run(&TEST, "testIntNextVersion", |this| {
        let type_value = getType(this, args![TYPE_INT])?;
        assert_same(1, type_value.call("getNextVersion", args![Value::Null])?);
        assert_same(2, type_value.call("getNextVersion", args![1])?);
        Ok(())
    });
}

#[test]
fn testDecimal128NextVersion() {
    run(&TEST, "testDecimal128NextVersion", |this| {
        let type_value = getType(this, args![TYPE_DECIMAL128])?;
        assert_same("1", type_value.call("getNextVersion", args![Value::Null])?);
        assert_same("2", type_value.call("getNextVersion", args!["1"])?);
        Ok(())
    });
}

#[test]
fn testDateTimeNextVersion() {
    run(&TEST, "testDateTimeNextVersion", |this| {
        let type_value = getType(this, args![TYPE_DATE])?;
        let current_value = new(DATE_TIME, &[])?;
        let mut next = type_value.call("getNextVersion", args![Value::Null])?;
        assert_instance_of(DATE_TIME, &next);
        assert_greater_than_or_equal(&current_value, &next);
        assert_less_than_or_equal(new(DATE_TIME, &[])?, &next);

        next = type_value.call(
            "getNextVersion",
            args![new(DATE_TIME, args!["2000-01-01"])?],
        )?;
        assert_instance_of(DATE_TIME, &next);
        assert_greater_than_or_equal(&current_value, &next);
        assert_less_than_or_equal(new(DATE_TIME, &[])?, &next);
        Ok(())
    });
}

#[test]
fn testDateTimeImmutableNextVersion() {
    run(&TEST, "testDateTimeImmutableNextVersion", |this| {
        let type_value = getType(this, args![TYPE_DATE_IMMUTABLE])?;
        let current_value = new(DATE_TIME, &[])?;
        let mut next = type_value.call("getNextVersion", args![Value::Null])?;
        assert_instance_of(DATE_TIME_IMMUTABLE, &next);
        assert_greater_than_or_equal(&current_value, &next);
        assert_less_than_or_equal(new(DATE_TIME_IMMUTABLE, &[])?, &next);

        next = type_value.call(
            "getNextVersion",
            args![new(DATE_TIME_IMMUTABLE, args!["2000-01-01"])?],
        )?;
        assert_instance_of(DATE_TIME_IMMUTABLE, &next);
        assert_greater_than_or_equal(&current_value, &next);
        assert_less_than_or_equal(new(DATE_TIME_IMMUTABLE, &[])?, &next);
        Ok(())
    });
}

#[test]
fn testObjectIdNextVersion() {
    run(&TEST, "testObjectIdNextVersion", |this| {
        let type_value = getType(this, args![TYPE_OBJECTID])?;
        let current_value = new(OBJECT_ID, &[])?;
        let mut next = type_value.call("getNextVersion", args![Value::Null])?;
        assert_instance_of(OBJECT_ID, &next);
        assert_greater_than(&current_value, &next);
        assert_less_than(new(OBJECT_ID, &[])?, &next);

        next = type_value.call("getNextVersion", args![current_value])?;
        assert_instance_of(OBJECT_ID, &next);
        assert_greater_than(&current_value, &next);
        assert_less_than(new(OBJECT_ID, &[])?, &next);
        Ok(())
    });
}

fn getType(_: &Case, a: &[Value]) -> R {
    let name = param(a, 0);
    let type_value = call_static(TYPE, "getType", args![name])?;

    assert_instance_of(VERSIONABLE, &type_value);

    Ok(type_value.clone())
}

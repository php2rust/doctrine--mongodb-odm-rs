//! Upstream: doctrine/mongodb-odm tests/Tests/Types/DateImmutableTypeTest.php

use crate::php::{test_case as base, *};

const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const TYPE_DATE_IMMUTABLE: &str = "date_immutable";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const TYPE_DATE: &str = "date";
const DATE_TIME: &str = "DateTime";
const DATE_TIME_ZONE: &str = "DateTimeZone";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const STD_CLASS: &str = "stdClass";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Types\\DateImmutableTypeTest",
    ..TestClass::PLAIN
};

#[test]
fn testGetDateTime() {
    run(&TEST, "testGetDateTime", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?;

        let timestamp = 100_000_000.001.to_value();
        let mut date_time = type_value.call("getDateTime", args![timestamp])?;
        assert_equals(&timestamp, date_time.call("format", args!["U.u"])?);

        let mongo_date = new(UTC_DATE_TIME, args![100_000_000_001_i64])?;
        date_time = type_value.call("getDateTime", args![mongo_date])?;
        assert_equals(&timestamp, date_time.call("format", args!["U.u"])?);
        Ok(())
    });
}

#[test]
fn testConvertToDatabaseValue() {
    run(&TEST, "testConvertToDatabaseValue", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?;

        assert_null(type_value.call("convertToDatabaseValue", args![Value::Null])?);

        let mut mongo_date = new(UTC_DATE_TIME, &[])?;
        assert_same(
            &mongo_date,
            type_value.call("convertToDatabaseValue", args![mongo_date])?,
        );

        let timestamp = 100_000_000.123.to_value();
        let date_time = call_static(
            DATE_TIME_IMMUTABLE,
            "createFromFormat",
            args!["U.u", text(&timestamp)],
        )?;
        mongo_date = new(UTC_DATE_TIME, args![100_000_000_123_i64])?;
        assert_equals(
            &mongo_date,
            type_value.call("convertToDatabaseValue", args![date_time])?,
        );
        assert_equals(
            &mongo_date,
            type_value.call("convertToDatabaseValue", args![timestamp])?,
        );
        assert_equals(
            &mongo_date,
            type_value.call(
                "convertToDatabaseValue",
                args![format!("{}", text(&timestamp))],
            )?,
        );
        assert_equals(
            &mongo_date,
            type_value.call("convertToDatabaseValue", args![mongo_date])?,
        );
        assert_equals(
            Value::Null,
            type_value.call("convertToDatabaseValue", args![Value::Null])?,
        );
        Ok(())
    });
}

#[test]
fn testConvertDateTime() {
    run(&TEST, "testConvertDateTime", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_DATE])?;

        let timestamp = 100_000_000.123.to_value();
        let mongo_date = new(UTC_DATE_TIME, args![100_000_000_123_i64])?;

        let date_time = call_static(
            DATE_TIME,
            "createFromFormat",
            args!["U.u", text(&timestamp)],
        )?;
        assert_equals(
            &mongo_date,
            type_value.call("convertToDatabaseValue", args![date_time])?,
        );
        Ok(())
    });
}

#[test]
fn testConvertOldDate() {
    run(&TEST, "testConvertOldDate", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?;

        let date_value = new(
            DATE_TIME_IMMUTABLE,
            args![
                "1900-01-01 00:00:00.123",
                new(DATE_TIME_ZONE, args!["UTC"])?
            ],
        )?;
        let timestamp = "-2208988800.123".to_value();
        assert_equals(
            type_value.call("convertToDatabaseValue", args![timestamp])?,
            type_value.call("convertToDatabaseValue", args![date_value])?,
        );
        Ok(())
    });
}

#[test]
fn testConvertToDatabaseValueWithInvalidValues() {
    run_with(
        &TEST,
        "testConvertToDatabaseValueWithInvalidValues",
        &[provideInvalidDateValues],
        |_, a| {
            let value = param(a, 0);
            let type_value = call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
                type_value.call("convertToDatabaseValue", args![value])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

fn provideInvalidDateValues(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "array" => array![array![]], "string" => array!["whatever"], "bool" => array![false], "object" => array![new(STD_CLASS, &[])?], "invalid string" => array!["foo"] },
    )
}

#[test]
fn testConvertToPHPValue() {
    run_with(
        &TEST,
        "testConvertToPHPValue",
        &[provideDatabaseToPHPValues],
        |this, a| {
            let input = param(a, 0);
            let output = param(a, 1);
            let type_value = call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?;
            let return_value = type_value.call("convertToPHPValue", args![input])?;

            assert_instance_of("DateTimeImmutable", &return_value);
            assertTimestampEquals(this, args![output, return_value])?;
            Ok(())
        },
    );
}

#[test]
fn testConvertToPHPValueDoesNotConvertNull() {
    run(&TEST, "testConvertToPHPValueDoesNotConvertNull", |_| {
        let type_value = call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?;

        assert_null(type_value.call("convertToPHPValue", args![Value::Null])?);
        Ok(())
    });
}

fn provideDatabaseToPHPValues(_: &Case, _: &[Value]) -> R {
    let yesterday = strtotime(args!["yesterday"])?;
    let mongo_date = new(
        UTC_DATE_TIME,
        args![ops::mul(&yesterday.clone(), &1000.to_value())?],
    )?;
    let date_time = new(DATE_TIME_IMMUTABLE, args![format!("@{}", text(&yesterday))])?;

    Ok(array![
        array![date_time, date_time],
        array![mongo_date, date_time],
        array![yesterday, date_time],
        array![date(args!["c", yesterday])?, date_time],
        array![
            new(UTC_DATE_TIME, args![100_000_000_123_i64])?,
            call_static(
                DATE_TIME_IMMUTABLE,
                "createFromFormat",
                args!["U.u", "100000000.123"]
            )?
        ]
    ])
}

#[test]
fn test32bit1900Date() {
    run(&TEST, "test32bit1900Date", |this| {
        if !identical(8, 4) {
            base::markTestSkipped(this, args!["Platform is not 32-bit"])?;
        }

        let type_value = call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
            type_value.call("convertToDatabaseValue", args!["1900-01-01"])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn test64bit1900Date() {
    run(&TEST, "test64bit1900Date", |this| {
        if !identical(8, 8) {
            base::markTestSkipped(this, args!["Platform is not 64-bit"])?;
        }

        let type_value = call_static(TYPE, "getType", args![TYPE_DATE_IMMUTABLE])?;
        let return_value = type_value.call("convertToDatabaseValue", args!["1900-01-01"])?;

        assert_instance_of(UTC_DATE_TIME, &return_value);
        assert_equals(
            new(
                UTC_DATE_TIME,
                args![ops::mul(
                    &strtotime(args!["1900-01-01"])?,
                    &1000.to_value()
                )?],
            )?,
            &return_value,
        );
        Ok(())
    });
}

fn assertTimestampEquals(_: &Case, a: &[Value]) -> R {
    let expected = param(a, 0);
    let actual = param(a, 1);
    assert_equals(
        expected.call("format", args!["U.u"])?,
        actual.call("format", args!["U.u"])?,
    );
    Ok(Value::Null)
}

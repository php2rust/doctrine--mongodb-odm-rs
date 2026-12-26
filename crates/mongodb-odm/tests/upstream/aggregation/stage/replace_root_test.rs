//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/ReplaceRootTest.php

use crate::php::*;

const USER: &str = "Documents\\User";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const CMS_COMMENT: &str = "Documents\\CmsComment";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\ReplaceRootTest",
    ..TestClass::BASE
};

#[test]
fn testTypeConversion() {
    run(&TEST, "testTypeConversion", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;

        let date_time = new(DATE_TIME_IMMUTABLE, args!["2000-01-01T00:00Z"])?;
        let mongo_date = new(UTC_DATE_TIME, args![date_time])?;
        let stage = builder
            .call("replaceRoot", &[])?
            .call("field", args!["isToday"])?
            .call("eq", args!["$createdAt", date_time])?;

        assert_equals(
            array! { "$replaceRoot" => array! { "newRoot" => array! { "isToday" => array! { "$eq" => array!["$createdAt", mongo_date] } } } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testTypeConversionWithDirectExpression() {
    run(&TEST, "testTypeConversionWithDirectExpression", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;

        let date_time = new(DATE_TIME_IMMUTABLE, args!["2000-01-01T00:00Z"])?;
        let mongo_date = new(UTC_DATE_TIME, args![date_time])?;
        let stage = builder.call(
            "replaceRoot",
            args![
                builder
                    .call("expr", &[])?
                    .call("field", args!["isToday"])?
                    .call("eq", args!["$createdAt", date_time])?
            ],
        )?;

        assert_equals(
            array! { "$replaceRoot" => array! { "newRoot" => array! { "isToday" => array! { "$eq" => array!["$createdAt", mongo_date] } } } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFieldNameConversion() {
    run(&TEST, "testFieldNameConversion", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![CMS_COMMENT])?;

        let stage = builder
            .call("replaceRoot", &[])?
            .call("field", args!["someField"])?
            .call("concat", args!["$authorIp", "foo"])?;

        assert_equals(
            array! { "$replaceRoot" => array! { "newRoot" => array! { "someField" => array! { "$concat" => array!["$ip", "foo"] } } } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFieldNameConversionWithDirectExpression() {
    run(
        &TEST,
        "testFieldNameConversionWithDirectExpression",
        |this| {
            let builder = this
                .dm()
                .call("createAggregationBuilder", args![CMS_COMMENT])?;

            let stage = builder.call("replaceRoot", args!["$authorIp"])?;

            assert_equals(
                array! { "$replaceRoot" => array! { "newRoot" => "$ip" } },
                stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/MatchStageTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const MATCH_STAGE: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\MatchStage";
const USER: &str = "Documents\\User";
const DATE_TIME: &str = "DateTime";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\MatchStageTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let match_stage = new(
            MATCH_STAGE,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        (match_stage.call("field", args!["someField"])?).call("equals", args!["someValue"])?;

        assert_same(
            array! { "$match" => array! { "someField" => "someValue" } },
            match_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("match", &[])?
            .call("field", args!["someField"])?
            .call("equals", args!["someValue"])?;

        assert_same(
            array![array! { "$match" => array! { "someField" => "someValue" } }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testTypeConversion() {
    run(&TEST, "testTypeConversion", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;

        let date_value = new(DATE_TIME, &[])?;
        let mongo_date = new(
            UTC_DATE_TIME,
            args![Value::Int(ops::to_int(
                &date_value.call("format", args!["Uv"])?
            ))],
        )?;
        let stage = builder
            .call("match", &[])?
            .call("field", args!["createdAt"])?
            .call("lte", args![date_value])?;

        assert_equals(
            array! { "$match" => array! { "createdAt" => array! { "$lte" => mongo_date } } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/LimitTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const LIMIT: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Limit";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\LimitTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let limit_stage = new(
            LIMIT,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                10
            ],
        )?;

        assert_same(
            array! { "$limit" => 10 },
            limit_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder.call("limit", args![10])?;

        assert_same(
            array![array! { "$limit" => 10 }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

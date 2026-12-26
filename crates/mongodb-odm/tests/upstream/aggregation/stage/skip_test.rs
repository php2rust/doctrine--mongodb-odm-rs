//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/SkipTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const SKIP: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Skip";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\SkipTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let skip_stage = new(
            SKIP,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                10
            ],
        )?;

        assert_same(
            array! { "$skip" => 10 },
            skip_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder.call("skip", args![10])?;

        assert_same(
            array![array! { "$skip" => 10 }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

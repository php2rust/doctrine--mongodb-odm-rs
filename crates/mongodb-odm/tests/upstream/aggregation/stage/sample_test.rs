//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/SampleTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const SAMPLE: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Sample";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\SampleTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let sample_stage = new(
            SAMPLE,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                10
            ],
        )?;

        assert_same(
            array! { "$sample" => array! { "size" => 10 } },
            sample_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder.call("sample", args![10])?;

        assert_same(
            array![array! { "$sample" => array! { "size" => 10 } }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

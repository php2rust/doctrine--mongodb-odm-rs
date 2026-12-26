//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/DensifyTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const DENSIFY: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Densify";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\DensifyTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let densify_stage = new(
            DENSIFY,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                "someField"
            ],
        )?;
        densify_stage
            .call("partitionByFields", args!["field1", "field2"])?
            .call("range", args!["full", 1])?;

        assert_equals(
            array! { "$densify" => cast_object(array! { "field" => "someField", "partitionByFields" => array!["field1", "field2"], "range" => cast_object(array! { "bounds" => "full", "step" => 1 }) }) },
            densify_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testStageWithPartialBounds() {
    run(&TEST, "testStageWithPartialBounds", |this| {
        let densify_stage = new(
            DENSIFY,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                "someField"
            ],
        )?;
        densify_stage
            .call("partitionByFields", args!["field1", "field2"])?
            .call("range", args![array![1.5, 2.5], 0.1])?;

        assert_equals(
            array! { "$densify" => cast_object(array! { "field" => "someField", "partitionByFields" => array!["field1", "field2"], "range" => cast_object(array! { "bounds" => array![1.5, 2.5], "step" => 0.1 }) }) },
            densify_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testStageWithRangeUnit() {
    run(&TEST, "testStageWithRangeUnit", |this| {
        let densify_stage = new(
            DENSIFY,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                "someField"
            ],
        )?;
        densify_stage
            .call("partitionByFields", args!["field1", "field2"])?
            .call("range", args!["full", 1, "minute"])?;

        assert_equals(
            array! { "$densify" => cast_object(array! { "field" => "someField", "partitionByFields" => array!["field1", "field2"], "range" => cast_object(array! { "bounds" => "full", "step" => 1, "unit" => "minute" }) }) },
            densify_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("densify", args!["someField"])?
            .call("range", args!["full", 1, "minute"])?;

        assert_equals(
            array![
                array! { "$densify" => cast_object(array! { "field" => "someField", "range" => cast_object(array! { "bounds" => "full", "step" => 1, "unit" => "minute" }) }) }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

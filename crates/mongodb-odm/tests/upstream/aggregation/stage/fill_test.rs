//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/FillTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const FILL: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Fill";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\FillTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        let fill_stage = new(FILL, args![builder])?;
        fill_stage
            .call("partitionByFields", args!["field1", "field2"])?
            .call("sortBy", args!["field1", 1])?
            .call("output", &[])?
            .call("field", args!["foo"])?
            .call("locf", &[])?
            .call("field", args!["bar"])?
            .call("linear", &[])?
            .call("field", args!["fixed"])?
            .call("value", args![0])?
            .call("field", args!["computed"])?
            .call(
                "value",
                args![
                    builder
                        .call("expr", &[])?
                        .call("multiply", args!["$value", 5])?
                ],
            )?;

        assert_equals(
            array! { "$fill" => cast_object(array! { "partitionByFields" => array!["field1", "field2"], "sortBy" => cast_object(array! { "field1" => 1 }), "output" => cast_object(array! { "foo" => array! { "method" => "locf" }, "bar" => array! { "method" => "linear" }, "fixed" => array! { "value" => 0 }, "computed" => array! { "value" => array! { "$multiply" => array!["$value", 5] } } }) }) },
            fill_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testStageWithExpressionAsPartition() {
    run(&TEST, "testStageWithExpressionAsPartition", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        let fill_stage = new(FILL, args![builder])?;
        fill_stage
            .call(
                "partitionBy",
                args![builder.call("expr", &[])?.call("year", args!["$field"])?],
            )?
            .call("sortBy", args!["field1", 1])?
            .call("output", &[])?
            .call("field", args!["foo"])?
            .call("locf", &[])?;

        assert_equals(
            array! { "$fill" => cast_object(array! { "partitionBy" => array! { "$year" => "$field" }, "sortBy" => cast_object(array! { "field1" => 1 }), "output" => cast_object(array! { "foo" => array! { "method" => "locf" } }) }) },
            fill_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testStageWithComplexSort() {
    run(&TEST, "testStageWithComplexSort", |this| {
        let fill_stage = new(
            FILL,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        fill_stage
            .call("partitionByFields", args!["field1", "field2"])?
            .call(
                "sortBy",
                args![array! { "field1" => "asc", "field2" => "desc" }],
            )?
            .call("output", &[])?
            .call("field", args!["foo"])?
            .call("locf", &[])?;

        assert_equals(
            array! { "$fill" => cast_object(array! { "partitionByFields" => array!["field1", "field2"], "sortBy" => cast_object(array! { "field1" => 1, "field2" => -1 }), "output" => cast_object(array! { "foo" => array! { "method" => "locf" } }) }) },
            fill_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("fill", &[])?
            .call("partitionBy", args!["$field1"])?
            .call("sortBy", args!["field1", 1])?
            .call("output", &[])?
            .call("field", args!["foo"])?
            .call("locf", &[])?
            .call("field", args!["bar"])?
            .call("linear", &[])?
            .call("field", args!["fixed"])?
            .call("value", args![0])?;

        assert_equals(
            array![
                array! { "$fill" => cast_object(array! { "partitionBy" => "$field1", "sortBy" => cast_object(array! { "field1" => 1 }), "output" => cast_object(array! { "foo" => array! { "method" => "locf" }, "bar" => array! { "method" => "linear" }, "fixed" => array! { "value" => 0 } }) }) }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

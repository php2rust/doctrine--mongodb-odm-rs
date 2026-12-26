//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/FacetTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const FACET: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Facet";
const LOGIC_EXCEPTION: &str = "LogicException";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const STD_CLASS: &str = "stdClass";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\FacetTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let nested_builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        nested_builder.call("sortByCount", args!["$tags"])?;

        let facet_stage = new(
            FACET,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        facet_stage
            .call("field", args!["someField"])?
            .call("pipeline", args![nested_builder])?
            .call("field", args!["otherField"])?
            .call(
                "pipeline",
                args![
                    aggregation_test_trait::getTestAggregationBuilder(this, &[])?
                        .call("sortByCount", args!["$comments"])?
                ],
            )?;

        assert_same(
            array! { "$facet" => array! { "someField" => array![array! { "$sortByCount" => "$tags" }], "otherField" => array![array! { "$sortByCount" => "$comments" }] } },
            facet_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let nested_builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        nested_builder.call("sortByCount", args!["$tags"])?;

        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("facet", &[])?
            .call("field", args!["someField"])?
            .call("pipeline", args![nested_builder])?
            .call("field", args!["otherField"])?
            .call(
                "pipeline",
                args![
                    aggregation_test_trait::getTestAggregationBuilder(this, &[])?
                        .call("sortByCount", args!["$comments"])?
                ],
            )?;

        assert_same(
            array![
                array! { "$facet" => array! { "someField" => array![array! { "$sortByCount" => "$tags" }], "otherField" => array![array! { "$sortByCount" => "$comments" }] } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testThrowsExceptionWithoutFieldName() {
    run(&TEST, "testThrowsExceptionWithoutFieldName", |this| {
        let facet_stage = new(
            FACET,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        expect_exception(LOGIC_EXCEPTION)
            .message("requires setting a current field using field().")
            .thrown_by(|| {
                facet_stage.call(
                    "pipeline",
                    args![aggregation_test_trait::getTestAggregationBuilder(
                        this,
                        &[]
                    )?],
                )?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testThrowsExceptionOnInvalidPipeline() {
    run(&TEST, "testThrowsExceptionOnInvalidPipeline", |this| {
        let facet_stage = new(
            FACET,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION)
            .message("expects either an aggregation builder or an aggregation stage.")
            .thrown_by(|| {
                facet_stage
                    .call("field", args!["someField"])?
                    .call("pipeline", args![new(STD_CLASS, &[])?])?;
                Ok(())
            })?;
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/ProjectTest.php

use crate::php::*;
use crate::upstream::aggregation::{aggregation_operators_provider_trait, aggregation_test_trait};

const PROJECT: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Project";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\ProjectTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let project_stage = new(
            PROJECT,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        project_stage
            .call("excludeFields", args![array!["_id"]])?
            .call("includeFields", args![array!["$field", "$otherField"]])?
            .call("field", args!["product"])?
            .call("multiply", args!["$field", 5])?;

        assert_same(
            array! { "$project" => array! { "_id" => false, "$field" => true, "$otherField" => true, "product" => array! { "$multiply" => array!["$field", 5] } } },
            project_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("project", &[])?
            .call("excludeFields", args![array!["_id"]])?
            .call("includeFields", args![array!["$field", "$otherField"]])?
            .call("field", args!["product"])?
            .call("multiply", args!["$field", 5])?;

        assert_same(
            array![
                array! { "$project" => array! { "_id" => false, "$field" => true, "$otherField" => true, "product" => array! { "$multiply" => array!["$field", 5] } } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testAccumulatorsWithMultipleArguments() {
    run_with(
        &TEST,
        "testAccumulatorsWithMultipleArguments",
        &[aggregation_operators_provider_trait::provideAccumulatorExpressionOperators],
        |this, a| {
            let expected = param(a, 0);
            let operator = param(a, 1);
            let args_value = param(a, 2);
            let project_stage = new(
                PROJECT,
                args![aggregation_test_trait::getTestAggregationBuilder(
                    this,
                    &[]
                )?],
            )?;
            project_stage
                .call("field", args!["something"])?
                .call(&text(&operator), &spread(&args_value)?)?;

            assert_same(
                array! { "$project" => array! { "something" => expected } },
                project_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

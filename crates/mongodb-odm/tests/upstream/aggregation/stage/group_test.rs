//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/GroupTest.php

use crate::php::*;
use crate::upstream::aggregation::{aggregation_operators_provider_trait, aggregation_test_trait};

const GROUP: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Group";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\GroupTest",
    ..TestClass::BASE
};

#[test]
fn testGroupAccumulators() {
    run_with(
        &TEST,
        "testGroupAccumulators",
        &[aggregation_operators_provider_trait::provideGroupAccumulatorExpressionOperators],
        |this, a| {
            let expected = param(a, 0);
            let operator = param(a, 1);
            let mut args_value = param(a, 2);
            let group_stage = new(
                GROUP,
                args![aggregation_test_trait::getTestAggregationBuilder(
                    this,
                    &[]
                )?],
            )?;
            args_value =
                aggregation_operators_provider_trait::resolveArgs(this, args![args_value])?;

            assert_same(
                &group_stage,
                group_stage
                    .call("field", args!["foo"])?
                    .call(&text(&operator), &spread(&args_value)?)?,
            );
            assert_same(
                array! { "$group" => array! { "foo" => expected } },
                group_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let group_stage = new(
            GROUP,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        group_stage
            .call("field", args!["_id"])?
            .call("expression", args!["$field"])?
            .call("field", args!["count"])?
            .call("sum", args![1])?;

        assert_same(
            array! { "$group" => array! { "_id" => "$field", "count" => array! { "$sum" => 1 } } },
            group_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("group", &[])?
            .call("field", args!["_id"])?
            .call("expression", args!["$field"])?
            .call("field", args!["count"])?
            .call("sum", args![1])?;

        assert_same(
            array![
                array! { "$group" => array! { "_id" => "$field", "count" => array! { "$sum" => 1 } } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testWithOperatorInId() {
    run(&TEST, "testWithOperatorInId", |this| {
        let group_stage = new(
            GROUP,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        group_stage
            .call("field", args!["_id"])?
            .call("year", args!["$dateField"])?
            .call("field", args!["count"])?
            .call("sum", args![1])?;

        assert_same(
            array! { "$group" => array! { "_id" => array! { "$year" => "$dateField" }, "count" => array! { "$sum" => 1 } } },
            group_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

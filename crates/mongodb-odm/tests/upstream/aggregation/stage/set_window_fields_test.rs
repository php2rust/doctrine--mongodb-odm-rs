//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/SetWindowFieldsTest.php

use crate::php::*;
use crate::upstream::aggregation::{aggregation_operators_provider_trait, aggregation_test_trait};

const SET_WINDOW_FIELDS: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\SetWindowFields";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\SetWindowFieldsTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        let set_window_fields_stage = new(SET_WINDOW_FIELDS, args![builder])?;
        set_window_fields_stage
            .call(
                "partitionBy",
                args![builder.call("expr", &[])?.call("year", args!["field1"])?],
            )?
            .call("sortBy", args!["field1", 1])?
            .call("output", &[])?
            .call("field", args!["foo"])?
            .call("locf", args!["$foo"])?
            .call("field", args!["bar"])?
            .call("linearFill", args!["$bar"])?
            .call("field", args!["previous"])?
            .call("shift", args!["$$ROOT", -1])?
            .call("field", args!["documentsSum"])?
            .call("sum", args!["$amount"])?
            .call("window", args![array!["unbounded", "current"]])?
            .call("field", args!["rangeSum"])?
            .call("sum", args!["$amount"])?
            .call("window", args![Value::Null, array![-1, 1]])?
            .call("field", args!["rangeSumWithUnit"])?
            .call("sum", args!["$amount"])?
            .call(
                "window",
                args![Value::Null, array!["current", "unbounded"], "second"],
            )?;

        assert_equals(
            array! { "$setWindowFields" => cast_object(array! { "partitionBy" => array! { "$year" => "field1" }, "sortBy" => cast_object(array! { "field1" => 1 }), "output" => cast_object(array! { "foo" => array! { "$locf" => "$foo" }, "bar" => array! { "$linearFill" => "$bar" }, "previous" => array! { "$shift" => array! { "output" => "$$ROOT", "by" => -1 } }, "documentsSum" => array! { "$sum" => "$amount", "window" => cast_object(array! { "documents" => array!["unbounded", "current"] }) }, "rangeSum" => array! { "$sum" => "$amount", "window" => cast_object(array! { "range" => array![-1, 1] }) }, "rangeSumWithUnit" => array! { "$sum" => "$amount", "window" => cast_object(array! { "range" => array!["current", "unbounded"], "unit" => "second" }) } }) }) },
            set_window_fields_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testOperators() {
    run_with(
        &TEST,
        "testOperators",
        &[
            aggregation_operators_provider_trait::provideGroupAccumulatorExpressionOperators,
            aggregation_operators_provider_trait::provideWindowExpressionOperators,
        ],
        |this, a| {
            let expected = param(a, 0);
            let operator = param(a, 1);
            let mut args_value = param(a, 2);
            args_value =
                aggregation_operators_provider_trait::resolveArgs(this, args![args_value])?;

            let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
            let set_window_fields_stage = new(SET_WINDOW_FIELDS, args![builder])?;
            set_window_fields_stage
                .call(
                    "partitionBy",
                    args![builder.call("expr", &[])?.call("year", args!["field1"])?],
                )?
                .call("sortBy", args!["field1", 1])?
                .call("output", &[])?
                .call("field", args!["foo"])?
                .call(&text(&operator), &spread(&args_value)?)?
                .call("window", args![array!["unbounded", "current"]])?;

            assert_equals(
                array! { "$setWindowFields" => cast_object(array! { "partitionBy" => array! { "$year" => "field1" }, "sortBy" => cast_object(array! { "field1" => 1 }), "output" => cast_object(array! { "foo" => array_merge(args![expected, array! { "window" => cast_object(array! { "documents" => array!["unbounded", "current"] }) }])? }) }) },
                set_window_fields_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testStageWithComplexSort() {
    run(&TEST, "testStageWithComplexSort", |this| {
        let set_window_fields_stage = new(
            SET_WINDOW_FIELDS,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        set_window_fields_stage
            .call("partitionBy", args!["$field1"])?
            .call(
                "sortBy",
                args![array! { "field1" => "asc", "field2" => "desc" }],
            )?
            .call("output", &[])?
            .call("field", args!["foo"])?
            .call("locf", args!["$foo"])?;

        assert_equals(
            array! { "$setWindowFields" => cast_object(array! { "partitionBy" => "$field1", "sortBy" => cast_object(array! { "field1" => 1, "field2" => -1 }), "output" => cast_object(array! { "foo" => array! { "$locf" => "$foo" } }) }) },
            set_window_fields_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("setWindowFields", &[])?
            .call("partitionBy", args!["$field1"])?
            .call("sortBy", args!["field1", 1])?
            .call("output", &[])?
            .call("field", args!["foo"])?
            .call("locf", args!["$foo"])?;

        assert_equals(
            array![
                array! { "$setWindowFields" => cast_object(array! { "partitionBy" => "$field1", "sortBy" => cast_object(array! { "field1" => 1 }), "output" => cast_object(array! { "foo" => array! { "$locf" => "$foo" } }) }) }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

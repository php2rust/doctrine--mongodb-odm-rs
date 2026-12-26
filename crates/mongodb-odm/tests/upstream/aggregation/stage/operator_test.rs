//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/OperatorTest.php

use crate::php::*;
use crate::upstream::aggregation::{aggregation_operators_provider_trait, aggregation_test_trait};

const BAD_METHOD_CALL_EXCEPTION: &str = "BadMethodCallException";
const EXPR: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Expr";
const ANONYMOUS143: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\OperatorTest\\Anonymous143";
const OPERATOR: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Operator";

/// The classes of the file.
pub fn declare() {
    class(ANONYMOUS143)
        .extends(OPERATOR)
        .method("getExpression", |this, _| {
            this.get("expr")?.call("getExpression", &[])
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\OperatorTest",
    ..TestClass::BASE
};

#[test]
fn testProxiedExpressionOperators() {
    run_with(
        &TEST,
        "testProxiedExpressionOperators",
        &[
            aggregation_operators_provider_trait::provideAccumulatorExpressionOperators,
            aggregation_operators_provider_trait::provideArithmeticExpressionOperators,
            aggregation_operators_provider_trait::provideArrayExpressionOperators,
            aggregation_operators_provider_trait::provideBooleanExpressionOperators,
            aggregation_operators_provider_trait::provideComparisonExpressionOperators,
            aggregation_operators_provider_trait::provideConditionalExpressionOperators,
            aggregation_operators_provider_trait::provideDataSizeExpressionOperators,
            aggregation_operators_provider_trait::provideDateExpressionOperators,
            aggregation_operators_provider_trait::provideMiscExpressionOperators,
            aggregation_operators_provider_trait::provideObjectExpressionOperators,
            aggregation_operators_provider_trait::provideSetExpressionOperators,
            aggregation_operators_provider_trait::provideStringExpressionOperators,
            aggregation_operators_provider_trait::provideTimestampExpressionOperators,
            aggregation_operators_provider_trait::provideTrigonometryExpressionOperators,
            aggregation_operators_provider_trait::provideTypeExpressionOperators,
        ],
        |this, a| {
            let expected = param(a, 0);
            let operator = param(a, 1);
            let mut args_value = param(a, 2);
            let stage = getStubStage(this, &[])?;
            args_value =
                aggregation_operators_provider_trait::resolveArgs(this, args![args_value])?;

            assert_same(&stage, stage.call(&text(&operator), &spread(&args_value)?)?);
            assert_same(&expected, stage.call("getExpression", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testExpression() {
    run(&TEST, "testExpression", |this| {
        let stage = getStubStage(this, &[])?;

        let nested_expr = aggregation_operators_provider_trait::createExpr(this, &[])?;
        nested_expr
            .call("field", args!["dayOfMonth"])?
            .call("dayOfMonth", args!["$dateField"])?
            .call("field", args!["dayOfWeek"])?
            .call("dayOfWeek", args!["$dateField"])?;

        assert_same(
            &stage,
            stage
                .call("field", args!["nested"])?
                .call("expression", args![nested_expr])?,
        );
        assert_same(
            array! { "nested" => array! { "dayOfMonth" => array! { "$dayOfMonth" => "$dateField" }, "dayOfWeek" => array! { "$dayOfWeek" => "$dateField" } } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testSwitch() {
    run(&TEST, "testSwitch", |this| {
        let stage = getStubStage(this, &[])?;

        stage
            .call("switch", &[])?
            .call(
                "case",
                args![
                    aggregation_operators_provider_trait::createExpr(this, &[])?
                        .call("eq", args!["$numElements", 0])?
                ],
            )?
            .call("then", args!["Zero elements given"])?
            .call(
                "case",
                args![
                    aggregation_operators_provider_trait::createExpr(this, &[])?
                        .call("eq", args!["$numElements", 1])?
                ],
            )?
            .call("then", args!["One element given"])?
            .call(
                "default",
                args![
                    aggregation_operators_provider_trait::createExpr(this, &[])?
                        .call("concat", args!["$numElements", " elements given"])?
                ],
            )?;

        assert_same(
            array! { "$switch" => array! { "branches" => array![array! { "case" => array! { "$eq" => array!["$numElements", 0] }, "then" => "Zero elements given" }, array! { "case" => array! { "$eq" => array!["$numElements", 1] }, "then" => "One element given" }], "default" => array! { "$concat" => array!["$numElements", " elements given"] } } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testCallingCaseWithoutSwitchThrowsException() {
    run(
        &TEST,
        "testCallingCaseWithoutSwitchThrowsException",
        |this| {
            let stage = getStubStage(this, &[])?;
            expect_exception(BAD_METHOD_CALL_EXCEPTION)
                .message(format!(
                    "{}::case requires a valid switch statement (call switch() first).",
                    EXPR
                ))
                .thrown_by(|| {
                    stage.call("case", args!["$field"])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testCallingThenWithoutCaseThrowsException() {
    run(&TEST, "testCallingThenWithoutCaseThrowsException", |this| {
        let stage = getStubStage(this, &[])?;
        expect_exception(BAD_METHOD_CALL_EXCEPTION)
            .message(format!(
                "{}::then requires a valid case statement (call case() first).",
                EXPR
            ))
            .thrown_by(|| {
                stage.call("then", args!["$field"])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testCallingThenWithoutCaseAfterSuccessfulCaseThrowsException() {
    run(
        &TEST,
        "testCallingThenWithoutCaseAfterSuccessfulCaseThrowsException",
        |this| {
            let stage = getStubStage(this, &[])?;

            stage
                .call("switch", &[])?
                .call("case", args!["$field"])?
                .call("then", args!["$field"])?;
            expect_exception(BAD_METHOD_CALL_EXCEPTION)
                .message(format!(
                    "{}::then requires a valid case statement (call case() first).",
                    EXPR
                ))
                .thrown_by(|| {
                    stage.call("then", args!["$field"])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testCallingDefaultWithoutSwitchThrowsException() {
    run(
        &TEST,
        "testCallingDefaultWithoutSwitchThrowsException",
        |this| {
            let stage = getStubStage(this, &[])?;
            expect_exception(BAD_METHOD_CALL_EXCEPTION)
                .message(format!(
                    "{}::default requires a valid switch statement (call switch() first).",
                    EXPR
                ))
                .thrown_by(|| {
                    stage.call("default", args!["$field"])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

fn getStubStage(this: &Case, _: &[Value]) -> R {
    new(
        ANONYMOUS143,
        args![aggregation_test_trait::getTestAggregationBuilder(
            this,
            &[]
        )?],
    )
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/ExprTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_operators_provider_trait;

const EXPR: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Expr";
const LOGIC_EXCEPTION: &str = "LogicException";
const BAD_METHOD_CALL_EXCEPTION: &str = "BadMethodCallException";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\ExprTest",
    ..TestClass::BASE
};

#[test]
fn testGenericOperator() {
    run_with(
        &TEST,
        "testGenericOperator",
        &[
            aggregation_operators_provider_trait::provideAccumulatorExpressionOperators,
            aggregation_operators_provider_trait::provideArithmeticExpressionOperators,
            aggregation_operators_provider_trait::provideArrayExpressionOperators,
            aggregation_operators_provider_trait::provideBooleanExpressionOperators,
            aggregation_operators_provider_trait::provideComparisonExpressionOperators,
            aggregation_operators_provider_trait::provideConditionalExpressionOperators,
            aggregation_operators_provider_trait::provideCustomExpressionOperators,
            aggregation_operators_provider_trait::provideDataSizeExpressionOperators,
            aggregation_operators_provider_trait::provideDateExpressionOperators,
            aggregation_operators_provider_trait::provideGroupAccumulatorExpressionOperators,
            aggregation_operators_provider_trait::provideMiscExpressionOperators,
            aggregation_operators_provider_trait::provideObjectExpressionOperators,
            aggregation_operators_provider_trait::provideSetExpressionOperators,
            aggregation_operators_provider_trait::provideStringExpressionOperators,
            aggregation_operators_provider_trait::provideTimestampExpressionOperators,
            aggregation_operators_provider_trait::provideTrigonometryExpressionOperators,
            aggregation_operators_provider_trait::provideTypeExpressionOperators,
            aggregation_operators_provider_trait::provideWindowExpressionOperators,
        ],
        |this, a| {
            let expected = param(a, 0);
            let operator = param(a, 1);
            let mut args_value = param(a, 2);
            let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;
            args_value =
                aggregation_operators_provider_trait::resolveArgs(this, args![args_value])?;

            assert_same(&expr, expr.call(&text(&operator), &spread(&args_value)?)?);
            assert_same(&expected, expr.call("getExpression", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testGenericOperatorWithField() {
    run_with(
        &TEST,
        "testGenericOperatorWithField",
        &[
            aggregation_operators_provider_trait::provideAccumulatorExpressionOperators,
            aggregation_operators_provider_trait::provideArithmeticExpressionOperators,
            aggregation_operators_provider_trait::provideArrayExpressionOperators,
            aggregation_operators_provider_trait::provideBooleanExpressionOperators,
            aggregation_operators_provider_trait::provideComparisonExpressionOperators,
            aggregation_operators_provider_trait::provideConditionalExpressionOperators,
            aggregation_operators_provider_trait::provideCustomExpressionOperators,
            aggregation_operators_provider_trait::provideDataSizeExpressionOperators,
            aggregation_operators_provider_trait::provideDateExpressionOperators,
            aggregation_operators_provider_trait::provideGroupAccumulatorExpressionOperators,
            aggregation_operators_provider_trait::provideMiscExpressionOperators,
            aggregation_operators_provider_trait::provideObjectExpressionOperators,
            aggregation_operators_provider_trait::provideSetExpressionOperators,
            aggregation_operators_provider_trait::provideStringExpressionOperators,
            aggregation_operators_provider_trait::provideTimestampExpressionOperators,
            aggregation_operators_provider_trait::provideTrigonometryExpressionOperators,
            aggregation_operators_provider_trait::provideTypeExpressionOperators,
            aggregation_operators_provider_trait::provideWindowExpressionOperators,
        ],
        |this, a| {
            let expected = param(a, 0);
            let operator = param(a, 1);
            let mut args_value = param(a, 2);
            let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;
            args_value =
                aggregation_operators_provider_trait::resolveArgs(this, args![args_value])?;

            assert_same(
                &expr,
                expr.call("field", args!["foo"])?
                    .call(&text(&operator), &spread(&args_value)?)?,
            );
            assert_same(
                array! { "foo" => expected },
                expr.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testExpr() {
    run(&TEST, "testExpr", |this| {
        let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;

        let new_expr = expr.call("expr", &[])?;
        assert_instance_of(EXPR, &new_expr);
        assert_not_same(&new_expr, &expr);
        Ok(())
    });
}

#[test]
fn testExpression() {
    run(&TEST, "testExpression", |this| {
        let nested_expr = aggregation_operators_provider_trait::createExpr(this, &[])?;
        nested_expr
            .call("field", args!["dayOfMonth"])?
            .call("dayOfMonth", args!["$dateField"])?
            .call("field", args!["dayOfWeek"])?
            .call("dayOfWeek", args!["$dateField"])?;

        let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("field", args!["nested"])?
                .call("expression", args![nested_expr])?,
        );
        assert_same(
            array! { "nested" => array! { "dayOfMonth" => array! { "$dayOfMonth" => "$dateField" }, "dayOfWeek" => array! { "$dayOfWeek" => "$dateField" } } },
            expr.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testExpressionWithoutField() {
    run(&TEST, "testExpressionWithoutField", |this| {
        let nested_expr = aggregation_operators_provider_trait::createExpr(this, &[])?;
        nested_expr
            .call("field", args!["dayOfMonth"])?
            .call("dayOfMonth", args!["$dateField"])?
            .call("field", args!["dayOfWeek"])?
            .call("dayOfWeek", args!["$dateField"])?;

        let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;
        expect_exception(LOGIC_EXCEPTION).thrown_by(|| {
            expr.call("expression", args![nested_expr])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testSwitch() {
    run(&TEST, "testSwitch", |this| {
        let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;

        expr.call("switch", &[])?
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
            expr.call("getExpression", &[])?,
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
            let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;
            expect_exception(BAD_METHOD_CALL_EXCEPTION)
                .message(format!(
                    "{}::case requires a valid switch statement (call switch() first).",
                    EXPR
                ))
                .thrown_by(|| {
                    expr.call("case", args!["$field"])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testCallingThenWithoutCaseThrowsException() {
    run(&TEST, "testCallingThenWithoutCaseThrowsException", |this| {
        let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;
        expect_exception(BAD_METHOD_CALL_EXCEPTION)
            .message(format!(
                "{}::then requires a valid case statement (call case() first).",
                EXPR
            ))
            .thrown_by(|| {
                expr.call("then", args!["$field"])?;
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
            let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;

            expr.call("switch", &[])?
                .call("case", args!["$field"])?
                .call("then", args!["$field"])?;
            expect_exception(BAD_METHOD_CALL_EXCEPTION)
                .message(format!(
                    "{}::then requires a valid case statement (call case() first).",
                    EXPR
                ))
                .thrown_by(|| {
                    expr.call("then", args!["$field"])?;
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
            let expr = aggregation_operators_provider_trait::createExpr(this, &[])?;
            expect_exception(BAD_METHOD_CALL_EXCEPTION)
                .message(format!(
                    "{}::default requires a valid switch statement (call switch() first).",
                    EXPR
                ))
                .thrown_by(|| {
                    expr.call("default", args!["$field"])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

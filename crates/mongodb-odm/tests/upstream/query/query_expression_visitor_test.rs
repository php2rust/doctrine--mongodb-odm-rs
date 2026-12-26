//! Upstream: doctrine/mongodb-odm tests/Tests/Query/QueryExpressionVisitorTest.php

use crate::php::{test_case as base, *};

const BAR: &str = "Documents\\Bars\\Bar";
const QUERY_EXPRESSION_VISITOR: &str = "Doctrine\\ODM\\MongoDB\\Query\\QueryExpressionVisitor";
const EXPR: &str = "Doctrine\\ODM\\MongoDB\\Query\\Expr";
const EXPRESSION_BUILDER: &str = "Doctrine\\Common\\Collections\\ExpressionBuilder";
const REGEX: &str = "MongoDB\\BSON\\Regex";
const COMPARISON: &str = "Doctrine\\Common\\Collections\\Expr\\Comparison";
const VALUE: &str = "Doctrine\\Common\\Collections\\Expr\\Value";
const RUNTIME_EXCEPTION: &str = "RuntimeException";
const COMPOSITE_EXPRESSION: &str = "Doctrine\\Common\\Collections\\Expr\\CompositeExpression";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Query\\QueryExpressionVisitorTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set(
        "queryBuilder",
        this.dm().call("createQueryBuilder", args![BAR])?,
    )?;
    this.set(
        "visitor",
        new(QUERY_EXPRESSION_VISITOR, args![this.get("queryBuilder")?])?,
    )?;
    Ok(Value::Null)
}

#[test]
fn testWalkComparison() {
    run_with(
        &TEST,
        "testWalkComparison",
        &[provideComparisons],
        |this, a| {
            let comparison = param(a, 0);
            let expected_query = param(a, 1);
            let expr = this.get("visitor")?.call("dispatch", args![comparison])?;

            assert_instance_of(EXPR, &expr);
            assert_equals(&expected_query, expr.call("getQuery", &[])?);
            Ok(())
        },
    );
}

fn provideComparisons(_: &Case, _: &[Value]) -> R {
    let builder = new(EXPRESSION_BUILDER, &[])?;

    Ok(array![
        array![
            builder.call("eq", args!["field", "value"])?,
            array! { "field" => "value" }
        ],
        array![
            builder.call("contains", args!["field", "value"])?,
            array! { "field" => new(REGEX, args!["value", ""])? }
        ],
        array![
            builder.call("gt", args!["field", "value"])?,
            array! { "field" => array! { "$gt" => "value" } }
        ],
        array![
            builder.call("gte", args!["field", "value"])?,
            array! { "field" => array! { "$gte" => "value" } }
        ],
        array![
            builder.call("in", args!["field", array![1, 2]])?,
            array! { "field" => array! { "$in" => array![1, 2] } }
        ],
        array![
            builder.call("isNull", args!["field"])?,
            array! { "field" => Value::Null }
        ],
        array![
            builder.call("lt", args!["field", "value"])?,
            array! { "field" => array! { "$lt" => "value" } }
        ],
        array![
            builder.call("lte", args!["field", "value"])?,
            array! { "field" => array! { "$lte" => "value" } }
        ],
        array![
            builder.call("neq", args!["field", "value"])?,
            array! { "field" => array! { "$ne" => "value" } }
        ],
        array![
            builder.call("notIn", args!["field", array![1, 2]])?,
            array! { "field" => array! { "$nin" => array![1, 2] } }
        ]
    ])
}

#[test]
fn testWalkComparisonShouldThrowExceptionForUnsupportedOperator() {
    run(
        &TEST,
        "testWalkComparisonShouldThrowExceptionForUnsupportedOperator",
        |this| {
            let comparison = new(
                COMPARISON,
                args!["field", "invalidOp", new(VALUE, args!["value"])?],
            )?;
            expect_exception(RUNTIME_EXCEPTION).thrown_by(|| {
                this.get("visitor")?.call("dispatch", args![comparison])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testWalkCompositeExpression() {
    run(&TEST, "testWalkCompositeExpression", |this| {
        let builder = new(EXPRESSION_BUILDER, &[])?;

        let composite_expr = builder.call(
            "andX",
            args![
                builder.call("eq", args!["a", 1])?,
                builder.call("neq", args!["a", 2])?,
                builder.call("eq", args!["b", 3])?
            ],
        )?;

        let expected_query = array! { "$and" => array![array! { "a" => 1 }, array! { "a" => array! { "$ne" => 2 } }, array! { "b" => 3 }] };

        let expr = this
            .get("visitor")?
            .call("dispatch", args![composite_expr])?;

        assert_instance_of(EXPR, &expr);
        assert_equals(&expected_query, expr.call("getQuery", &[])?);
        Ok(())
    });
}

#[test]
fn testWalkCompositeExpressionShouldThrowExceptionForUnsupportedComposite() {
    run(
        &TEST,
        "testWalkCompositeExpressionShouldThrowExceptionForUnsupportedComposite",
        |this| {
            let composite_expr = new(COMPOSITE_EXPRESSION, args!["invalidComposite", array![]])?;
            expect_exception(RUNTIME_EXCEPTION).thrown_by(|| {
                this.get("visitor")?
                    .call("dispatch", args![composite_expr])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testWalkValue() {
    run(&TEST, "testWalkValue", |this| {
        assert_equals(
            "value",
            this.get("visitor")?
                .call("walkValue", args![new(VALUE, args!["value"])?])?,
        );
        Ok(())
    });
}

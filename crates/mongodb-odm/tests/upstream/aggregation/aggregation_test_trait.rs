//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/AggregationTestTrait.php

use crate::php::{mocks, *};

const USER: &str = "Documents\\User";
const BUILDER: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Builder";
const EXPR: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Expr";
const QUERY_EXPR: &str = "Doctrine\\ODM\\MongoDB\\Query\\Expr";

pub fn getTestAggregationBuilder(this: &Case, a: &[Value]) -> R {
    let document_name = param_or(a, 0, USER);
    new(BUILDER, args![this.dm(), document_name])
}

pub fn getMockAggregationExpr(_: &Case, _: &[Value]) -> R {
    Ok(mocks::create_mock(EXPR))
}

pub fn getMockQueryExpr(_: &Case, _: &[Value]) -> R {
    Ok(mocks::create_mock(QUERY_EXPR))
}

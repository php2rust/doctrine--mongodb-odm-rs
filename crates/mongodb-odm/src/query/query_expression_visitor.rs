//! `QueryExpressionVisitor`: a `Criteria` expression as a query expression.
//!
//! Upstream: doctrine/mongodb-odm src/Query/QueryExpressionVisitor.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_doctrine_collections::expr::{
    Comparison, CompositeExpression, ExpressionVisitor, Value as ExpressionValue,
};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::Regex;

use super::Builder;
use crate::{mongodb_exception, util};

/// `QueryExpressionVisitor`.
#[derive(Debug)]
pub struct QueryExpressionVisitor<'a> {
    builder: &'a Builder,
}

impl<'a> QueryExpressionVisitor<'a> {
    /// `new QueryExpressionVisitor($builder)`.
    pub const fn new(builder: &'a Builder) -> Self {
        Self { builder }
    }
}

fn list(value: &Value) -> PhpArray {
    match value {
        Value::Array(array) => array.clone(),
        other => PhpArray::list([other.clone()]),
    }
}

impl ExpressionVisitor for QueryExpressionVisitor<'_> {
    /// A query expression ([`Expr`](super::Expr) as a value), or the value of a
    /// comparison.
    type Output = Result<Value, Thrown>;

    fn walk_comparison(&mut self, comparison: &Comparison) -> Self::Output {
        let value = self.walk_value(comparison.get_value())?;
        let mut expr = self.builder.expr();
        expr.field(comparison.get_field());
        match comparison.get_operator() {
            Comparison::EQ => expr.equals(value),
            Comparison::GT => expr.gt(value),
            Comparison::GTE => expr.gte(value),
            Comparison::IN => expr.r#in(&list(&value)),
            Comparison::LT => expr.lt(value),
            Comparison::LTE => expr.lte(value),
            Comparison::NEQ => expr.not_equal(value),
            Comparison::NIN => expr.not_in(&list(&value)),
            Comparison::CONTAINS => {
                let pattern = util::to_string(&value)?;
                expr.equals(Regex::new(pattern.as_bytes(), b"")?.object())
            }
            other => {
                return Err(mongodb_exception::runtime(format!(
                    "Unknown comparison operator: {other}"
                )));
            }
        };
        Ok(expr.into())
    }

    fn walk_composite_expression(&mut self, expr: &CompositeExpression) -> Self::Output {
        let r#type = expr.get_type();
        if ![CompositeExpression::TYPE_AND, CompositeExpression::TYPE_OR].contains(&r#type) {
            return Err(mongodb_exception::runtime(format!(
                "Unknown composite {type}"
            )));
        }
        let mut output = self.builder.expr();
        for child in expr.get_expression_list() {
            let child = self.dispatch(child)?;
            if r#type == CompositeExpression::TYPE_AND {
                output.add_and([child]);
            } else {
                output.add_or([child]);
            }
        }
        Ok(output.into())
    }

    fn walk_value(&mut self, value: &ExpressionValue) -> Self::Output {
        Ok(value.get_value().clone())
    }
}

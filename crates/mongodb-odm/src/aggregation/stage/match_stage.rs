//! `$match`: the criteria of a query as a stage.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/MatchStage.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};

use super::{Builder, Stage, StageState, stage};
use crate::arguments::{Answer, IntoArguments};
use crate::query;

/// A `$match` stage.
pub type MatchStage = Stage<MatchState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\MatchStage`.
#[derive(Debug)]
pub struct MatchState(query::Expr);

impl MatchState {
    /// `new MatchStage($builder)`.
    pub fn new(builder: &Builder) -> Self {
        Self(builder.match_expr())
    }
}

impl StageState for MatchState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\MatchStage";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let query = self.0.get_query()?;
        if query.is_empty() {
            return Ok(None);
        }
        stage("$match", query)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        call_query(stage, method, arguments)
    }
}

/// A stage with the criteria of a query: `MatchStage` and the classes that
/// extend it.
pub trait WithQuery: StageState {
    /// The query expression.
    fn query(&mut self) -> &mut query::Expr;
}

impl WithQuery for MatchState {
    fn query(&mut self) -> &mut query::Expr {
        &mut self.0
    }
}

/// [`StageState::call`] for the methods that change the query expression.
pub(super) fn call_query<S: WithQuery>(
    stage: &Stage<S>,
    method: &str,
    arguments: &[Value],
) -> Answer {
    if method.eq_ignore_ascii_case("expr") {
        return Some(Ok(stage.builder().match_expr().into()));
    }
    if !METHODS.iter().any(|name| name.eq_ignore_ascii_case(method)) {
        return None;
    }
    let result = stage.state().query().call(method, arguments)?;
    Some(result.map(|_| stage.into()))
}

const METHODS: &[&str] = &[
    "addAnd",
    "addNor",
    "addOr",
    "all",
    "elemMatch",
    "equals",
    "exists",
    "field",
    "geoIntersects",
    "geoWithin",
    "geoWithinBox",
    "geoWithinCenter",
    "geoWithinCenterSphere",
    "geoWithinPolygon",
    "gt",
    "gte",
    "in",
    "includesReferenceTo",
    "language",
    "lt",
    "lte",
    "mod",
    "not",
    "notEqual",
    "notIn",
    "range",
    "references",
    "size",
    "text",
    "type",
];

impl<S: WithQuery> Stage<S> {
    fn change_query(&self, change: impl FnOnce(&mut query::Expr)) -> Self {
        self.update(|state| change(state.query()))
    }

    /// `addAnd($expression, ...$expressions)`: adds expressions to `$and`.
    #[must_use]
    pub fn add_and(&self, expressions: impl IntoArguments) -> Self {
        self.change_query(|query| {
            query.add_and(expressions.into_arguments());
        })
    }

    /// `addNor($expression, ...$expressions)`: adds expressions to `$nor`.
    #[must_use]
    pub fn add_nor(&self, expressions: impl IntoArguments) -> Self {
        self.change_query(|query| {
            query.add_nor(expressions.into_arguments());
        })
    }

    /// `addOr($expression, ...$expressions)`: adds expressions to `$or`.
    #[must_use]
    pub fn add_or(&self, expressions: impl IntoArguments) -> Self {
        self.change_query(|query| {
            query.add_or(expressions.into_arguments());
        })
    }

    /// `all($values)`: `$all`.
    #[must_use]
    pub fn all(&self, values: PhpArray) -> Self {
        self.change_query(|query| {
            query.all(values);
        })
    }

    /// `elemMatch($expression)`: `$elemMatch`.
    #[must_use]
    pub fn elem_match(&self, expression: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.elem_match(expression);
        })
    }

    /// `equals($value)`: the field has this value.
    #[must_use]
    pub fn equals(&self, value: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.equals(value);
        })
    }

    /// `exists($bool)`: `$exists`.
    #[must_use]
    pub fn exists(&self, exists: bool) -> Self {
        self.change_query(|query| {
            query.exists(exists);
        })
    }

    /// `expr()`: a new query expression.
    pub fn expr(&self) -> query::Expr {
        self.builder().match_expr()
    }

    /// `field($field)`: sets the current field.
    #[must_use]
    pub fn field(&self, field: &str) -> Self {
        self.change_query(|query| {
            query.field(field);
        })
    }

    /// `geoIntersects($geometry)`: `$geoIntersects`.
    #[must_use]
    pub fn geo_intersects(&self, geometry: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.geo_intersects(geometry);
        })
    }

    /// `geoWithin($geometry)`: `$geoWithin`.
    #[must_use]
    pub fn geo_within(&self, geometry: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.geo_within(geometry);
        })
    }

    /// `geoWithinBox($x1, $y1, $x2, $y2)`.
    #[must_use]
    pub fn geo_within_box(&self, x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        self.change_query(|query| {
            query.geo_within_box(x1, y1, x2, y2);
        })
    }

    /// `geoWithinCenter($x, $y, $radius)`.
    #[must_use]
    pub fn geo_within_center(&self, x: f64, y: f64, radius: f64) -> Self {
        self.change_query(|query| {
            query.geo_within_center(x, y, radius);
        })
    }

    /// `geoWithinCenterSphere($x, $y, $radius)`.
    #[must_use]
    pub fn geo_within_center_sphere(&self, x: f64, y: f64, radius: f64) -> Self {
        self.change_query(|query| {
            query.geo_within_center_sphere(x, y, radius);
        })
    }

    /// `geoWithinPolygon($point1, $point2, $point3, ...$points)`.
    #[must_use]
    pub fn geo_within_polygon(&self, points: impl IntoIterator<Item = [f64; 2]>) -> Self {
        self.change_query(|query| {
            query.geo_within_polygon(
                points
                    .into_iter()
                    .map(|point| PhpArray::list(point.map(Value::Float))),
            );
        })
    }

    /// `gt($value)`: `$gt`.
    #[must_use]
    pub fn gt(&self, value: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.gt(value);
        })
    }

    /// `gte($value)`: `$gte`.
    #[must_use]
    pub fn gte(&self, value: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.gte(value);
        })
    }

    /// `in($values)`: `$in`.
    #[must_use]
    pub fn r#in(&self, values: &PhpArray) -> Self {
        self.change_query(|query| {
            query.r#in(values);
        })
    }

    /// `includesReferenceTo($document)`: the field, a list of references,
    /// has a reference to the document.
    #[must_use]
    pub fn includes_reference_to(&self, document: &Object) -> Self {
        self.change_query(|query| {
            query.includes_reference_to(document);
        })
    }

    /// `language($language)`: the language of the text search.
    #[must_use]
    pub fn language(&self, language: &str) -> Self {
        self.change_query(|query| {
            query.language(language);
        })
    }

    /// `lt($value)`: `$lt`.
    #[must_use]
    pub fn lt(&self, value: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.lt(value);
        })
    }

    /// `lte($value)`: `$lte`.
    #[must_use]
    pub fn lte(&self, value: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.lte(value);
        })
    }

    /// `mod($divisor, $remainder)`: `$mod`.
    #[must_use]
    pub fn r#mod(&self, divisor: impl Into<Value>, remainder: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.r#mod(divisor, remainder);
        })
    }

    /// `not($expression)`: `$not`.
    #[must_use]
    pub fn not(&self, expression: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.not(expression);
        })
    }

    /// `notEqual($value)`: `$ne`.
    #[must_use]
    pub fn not_equal(&self, value: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.not_equal(value);
        })
    }

    /// `notIn($values)`: `$nin`.
    #[must_use]
    pub fn not_in(&self, values: &PhpArray) -> Self {
        self.change_query(|query| {
            query.not_in(values);
        })
    }

    /// `range($start, $end)`: from `start` on, below `end`.
    #[must_use]
    pub fn range(&self, start: impl Into<Value>, end: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.range(start, end);
        })
    }

    /// `references($document)`: the field is a reference to the document.
    #[must_use]
    pub fn references(&self, document: &Object) -> Self {
        self.change_query(|query| {
            query.references(document);
        })
    }

    /// `size($size)`: `$size`.
    #[must_use]
    pub fn size(&self, size: i64) -> Self {
        self.change_query(|query| {
            query.size(size);
        })
    }

    /// `text($search)`: a text search.
    #[must_use]
    pub fn text(&self, search: &str) -> Self {
        self.change_query(|query| {
            query.text(search);
        })
    }

    /// `type($type)`: `$type`.
    #[must_use]
    pub fn r#type(&self, r#type: impl Into<Value>) -> Self {
        self.change_query(|query| {
            query.r#type(r#type);
        })
    }
}

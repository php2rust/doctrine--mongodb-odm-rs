//! `$bucket` and `$bucketAuto`, with their outputs.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/AbstractBucket.php src/Aggregation/Stage/Bucket.php src/Aggregation/Stage/BucketAuto.php src/Aggregation/Stage/Bucket/AbstractOutput.php src/Aggregation/Stage/Bucket/BucketAutoOutput.php src/Aggregation/Stage/Bucket/BucketOutput.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};

use super::operator_stages::convert_expression;
use super::{Builder, Expr, Shared, Stage, StageState, WithExpr, call_expr, stage};
use crate::arguments::{Answer, Arguments, IntoArguments, answers};
use crate::util;

/// `AbstractBucket`: the grouping and the output.
struct Grouping<O> {
    group_by: Value,
    output: Arc<Shared<O>>,
    /// `output()` was called.
    has_output: bool,
}

impl<O: WithExpr> Grouping<O> {
    fn new(output: O) -> Self {
        Self {
            group_by: Value::Null,
            output: Shared::new(output),
            has_output: false,
        }
    }

    fn expression(
        &self,
        name: &str,
        fields: &PhpArray,
        builder: &Builder,
    ) -> Result<Option<PhpArray>, Thrown> {
        let mut bucket = php_array! {
            "groupBy" => convert_expression(builder, &self.group_by)?,
        };
        bucket.union(fields);
        if self.has_output {
            let output = self.output.state().expr().get_expression()?;
            bucket.insert("output", output.into());
        }
        stage(name, bucket)
    }
}

/// A `$bucket` stage.
pub type Bucket = Stage<BucketState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Bucket`.
pub struct BucketState {
    grouping: Grouping<BucketOutputState>,
    boundaries: Value,
    default: Value,
}

impl BucketState {
    /// The constructor.
    pub fn new(builder: &Builder) -> Self {
        Self {
            grouping: Grouping::new(BucketOutputState(builder.expr())),
            boundaries: Value::Null,
            default: Value::Null,
        }
    }
}

impl StageState for BucketState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Bucket";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut fields = php_array! { "boundaries" => self.boundaries.clone() };
        if !self.default.is_null() {
            fields.insert("default", self.default.clone());
        }
        self.grouping.expression("$bucket", &fields, builder)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "groupBy" => stage.group_by(a.value(0)),
            "boundaries" => stage.boundaries(a.rest(0)),
            "defaultBucket" => stage.default_bucket(a.value(0)),
            "output" => stage.output(),
        })
    }
}

impl Stage<BucketState> {
    /// `groupBy($expression)`: the value to group by.
    #[must_use]
    pub fn group_by(&self, expression: impl Into<Value>) -> Self {
        self.update(|state| state.grouping.group_by = expression.into())
    }

    /// `boundaries(...$boundaries)`: the limits of the buckets.
    #[must_use]
    pub fn boundaries(&self, boundaries: impl IntoArguments) -> Self {
        self.update(|state| {
            state.boundaries = Value::Array(PhpArray::list(boundaries.into_arguments()));
        })
    }

    /// `defaultBucket($default)`: the `_id` for the other documents.
    #[must_use]
    pub fn default_bucket(&self, default: impl Into<Value>) -> Self {
        self.update(|state| state.default = default.into())
    }

    /// `output()`: the fields of the output.
    pub fn output(&self) -> BucketOutput {
        let output = {
            let mut state = self.state();
            state.grouping.has_output = true;
            state.grouping.output.clone()
        };
        self.part(&output)
    }
}

/// The output of a `$bucket` stage.
pub type BucketOutput = Stage<BucketOutputState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Bucket\BucketOutput`.
#[derive(Debug)]
pub struct BucketOutputState(Expr);

impl StageState for BucketOutputState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Bucket\\BucketOutput";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        self.0.get_expression().map(Some)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        let known = answers!(method, {
            "groupBy" => stage.group_by(a.value(0)),
            "boundaries" => stage.boundaries(a.rest(0)),
            "defaultBucket" => stage.default_bucket(a.value(0)),
        });
        known.or_else(|| call_expr(stage, method, arguments))
    }
}

impl WithExpr for BucketOutputState {
    fn expr(&self) -> &Expr {
        &self.0
    }
}

impl Stage<BucketOutputState> {
    /// [`Stage::group_by`] of the `$bucket` stage.
    pub fn group_by(&self, expression: impl Into<Value>) -> Bucket {
        self.parent::<BucketState>().group_by(expression)
    }

    /// [`Stage::boundaries`] of the `$bucket` stage.
    pub fn boundaries(&self, boundaries: impl IntoArguments) -> Bucket {
        self.parent::<BucketState>().boundaries(boundaries)
    }

    /// [`Stage::default_bucket`] of the `$bucket` stage.
    pub fn default_bucket(&self, default: impl Into<Value>) -> Bucket {
        self.parent::<BucketState>().default_bucket(default)
    }
}

/// A `$bucketAuto` stage.
pub type BucketAuto = Stage<BucketAutoState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\BucketAuto`.
pub struct BucketAutoState {
    grouping: Grouping<BucketAutoOutputState>,
    buckets: Option<i64>,
    granularity: Option<String>,
}

impl BucketAutoState {
    /// The constructor.
    pub fn new(builder: &Builder) -> Self {
        Self {
            grouping: Grouping::new(BucketAutoOutputState(builder.expr())),
            buckets: None,
            granularity: None,
        }
    }
}

impl StageState for BucketAutoState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\BucketAuto";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut fields = PhpArray::new();
        fields.insert(Key::from("buckets"), util::nullable(self.buckets));
        if let Some(granularity) = &self.granularity {
            fields.insert("granularity", granularity.as_str().into());
        }
        self.grouping.expression("$bucketAuto", &fields, builder)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "groupBy" => stage.group_by(a.value(0)),
            "buckets" => stage.buckets(a.int(0)),
            "granularity" => stage.granularity(&a.string(0)),
            "output" => stage.output(),
        })
    }
}

impl Stage<BucketAutoState> {
    /// `groupBy($expression)`: the value to group by.
    #[must_use]
    pub fn group_by(&self, expression: impl Into<Value>) -> Self {
        self.update(|state| state.grouping.group_by = expression.into())
    }

    /// `buckets($buckets)`: the number of buckets.
    #[must_use]
    pub fn buckets(&self, buckets: i64) -> Self {
        self.update(|state| state.buckets = Some(buckets))
    }

    /// `granularity($granularity)`: the series of preferred numbers.
    #[must_use]
    pub fn granularity(&self, granularity: &str) -> Self {
        self.update(|state| state.granularity = Some(granularity.to_owned()))
    }

    /// `output()`: the fields of the output.
    pub fn output(&self) -> BucketAutoOutput {
        let output = {
            let mut state = self.state();
            state.grouping.has_output = true;
            state.grouping.output.clone()
        };
        self.part(&output)
    }
}

/// The output of a `$bucketAuto` stage.
pub type BucketAutoOutput = Stage<BucketAutoOutputState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Bucket\BucketAutoOutput`.
#[derive(Debug)]
pub struct BucketAutoOutputState(Expr);

impl StageState for BucketAutoOutputState {
    const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Bucket\\BucketAutoOutput";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        self.0.get_expression().map(Some)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        let known = answers!(method, {
            "groupBy" => stage.group_by(a.value(0)),
            "buckets" => stage.buckets(a.int(0)),
            "granularity" => stage.granularity(&a.string(0)),
        });
        known.or_else(|| call_expr(stage, method, arguments))
    }
}

impl WithExpr for BucketAutoOutputState {
    fn expr(&self) -> &Expr {
        &self.0
    }
}

impl Stage<BucketAutoOutputState> {
    /// [`Stage::group_by`] of the `$bucketAuto` stage.
    pub fn group_by(&self, expression: impl Into<Value>) -> BucketAuto {
        self.parent::<BucketAutoState>().group_by(expression)
    }

    /// [`Stage::buckets`] of the `$bucketAuto` stage.
    pub fn buckets(&self, buckets: i64) -> BucketAuto {
        self.parent::<BucketAutoState>().buckets(buckets)
    }

    /// [`Stage::granularity`] of the `$bucketAuto` stage.
    pub fn granularity(&self, granularity: &str) -> BucketAuto {
        self.parent::<BucketAutoState>().granularity(granularity)
    }
}

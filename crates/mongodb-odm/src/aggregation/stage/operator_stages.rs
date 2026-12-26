//! The stages whose operators build an expression.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/Operator.php src/Aggregation/Stage/AbstractReplace.php src/Aggregation/Stage/AddFields.php src/Aggregation/Stage/Group.php src/Aggregation/Stage/Project.php src/Aggregation/Stage/Redact.php src/Aggregation/Stage/ReplaceRoot.php src/Aggregation/Stage/ReplaceWith.php src/Aggregation/Stage/Set.php src/Aggregation/Operator/ProvidesGroupAccumulatorOperators.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};

use super::super::expr::{map_array, prepare_field_reference};
use super::{Builder, Expr, Operate, Stage, StageState, WithExpr, call_expr, stage};
use crate::arguments::{Answer, Arguments, answers};
use crate::{types, util};

/// A stage that is only an operator with an expression.
macro_rules! expression_stage {
    ($(#[$doc:meta])* $name:ident, $state:ident, $class:literal, $operator:literal) => {
        $(#[$doc])*
        pub type $name = Stage<$state>;

        #[doc = concat!("`Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\", $class, "`.")]
        #[derive(Debug)]
        pub struct $state(Expr);

        impl $state {
            /// The constructor.
            pub fn new(builder: &Builder) -> Self {
                Self(builder.expr())
            }
        }

        impl StageState for $state {
            const CLASS: &'static str =
                concat!("Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\", $class);

            fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
                stage($operator, self.0.get_expression()?)
            }

            fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
                call_expr(stage, method, arguments)
            }
        }

        impl WithExpr for $state {
            fn expr(&self) -> &Expr {
                &self.0
            }
        }
    };
}

expression_stage!(
    /// An `$addFields` stage.
    AddFields,
    AddFieldsState,
    "AddFields",
    "$addFields"
);
expression_stage!(
    /// A `$group` stage.
    Group,
    GroupState,
    "Group",
    "$group"
);
expression_stage!(
    /// A `$redact` stage.
    Redact,
    RedactState,
    "Redact",
    "$redact"
);
expression_stage!(
    /// A `$set` stage.
    Set,
    SetState,
    "Set",
    "$set"
);

/// A `$project` stage.
pub type Project = Stage<ProjectState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Project`.
#[derive(Debug)]
pub struct ProjectState(Expr);

impl ProjectState {
    /// The constructor.
    pub fn new(builder: &Builder) -> Self {
        Self(builder.expr())
    }
}

impl StageState for ProjectState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Project";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage("$project", self.0.get_expression()?)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        let known = answers!(method, {
            "includeFields" => stage.include_fields(a.array(0).values().filter_map(name)),
            "excludeFields" => stage.exclude_fields(a.array(0).values().filter_map(name)),
        });
        known.or_else(|| call_expr(stage, method, arguments))
    }
}

fn name(value: &Value) -> Option<String> {
    util::lossy(value).ok()
}

impl WithExpr for ProjectState {
    fn expr(&self) -> &Expr {
        &self.0
    }
}

impl Stage<ProjectState> {
    /// `includeFields($fields)`: keeps the fields.
    #[must_use]
    pub fn include_fields(&self, fields: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.fields(fields, true)
    }

    /// `excludeFields($fields)`: removes the fields.
    #[must_use]
    pub fn exclude_fields(&self, fields: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.fields(fields, false)
    }

    fn fields(&self, fields: impl IntoIterator<Item = impl AsRef<str>>, include: bool) -> Self {
        for field in fields {
            drop(
                self.operate("field", vec![field.as_ref().into()])
                    .operate("expression", vec![include.into()]),
            );
        }
        self.clone()
    }
}

/// `AbstractReplace`: an expression of the caller, or the operators of the
/// stage.
#[derive(Debug)]
struct Replace {
    expr: Expr,
    expression: Value,
}

impl Replace {
    fn new(builder: &Builder, expression: impl Into<Value>) -> Self {
        Self {
            expr: builder.expr(),
            expression: expression.into(),
        }
    }

    fn expression(&self, builder: &Builder) -> Result<Value, Thrown> {
        if self.expression.is_null() {
            return self.expr.get_expression().map(Value::Array);
        }
        convert_expression(builder, &self.expression)
    }
}

/// `convertExpression($expression)` of a stage: field names as in the
/// database, values as the types of the ODM convert them.
pub(super) fn convert_expression(builder: &Builder, expression: &Value) -> Result<Value, Thrown> {
    if let Value::Array(array) = expression {
        return map_array(array, |value| convert_expression(builder, value));
    }
    match prepare_field_reference(expression, || builder.persister())? {
        Some(reference) => Ok(reference),
        None => types::convert_php_to_database_value(&Expr::convert_expression(expression)?),
    }
}

/// A `$replaceRoot` stage.
pub type ReplaceRoot = Stage<ReplaceRootState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\ReplaceRoot`.
#[derive(Debug)]
pub struct ReplaceRootState(Replace);

impl ReplaceRootState {
    /// The constructor. With `Value::Null`, the operators of the stage build
    /// the document.
    pub fn new(builder: &Builder, expression: impl Into<Value>) -> Self {
        Self(Replace::new(builder, expression))
    }
}

impl StageState for ReplaceRootState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\ReplaceRoot";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage(
            "$replaceRoot",
            php_array! { "newRoot" => self.0.expression(builder)? },
        )
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        call_expr(stage, method, arguments)
    }
}

impl WithExpr for ReplaceRootState {
    fn expr(&self) -> &Expr {
        &self.0.expr
    }
}

/// A `$replaceWith` stage.
pub type ReplaceWith = Stage<ReplaceWithState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\ReplaceWith`.
#[derive(Debug)]
pub struct ReplaceWithState(Replace);

impl ReplaceWithState {
    /// The constructor. With `Value::Null`, the operators of the stage build
    /// the document.
    pub fn new(builder: &Builder, expression: impl Into<Value>) -> Self {
        Self(Replace::new(builder, expression))
    }
}

impl StageState for ReplaceWithState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\ReplaceWith";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage("$replaceWith", self.0.expression(builder)?)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        call_expr(stage, method, arguments)
    }
}

impl WithExpr for ReplaceWithState {
    fn expr(&self) -> &Expr {
        &self.0.expr
    }
}

//! `$fill` and its output.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/Fill.php src/Aggregation/Stage/Fill/Output.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};

use super::{Builder, Expr, Shared, Stage, StageState, sort_fields, stage};
use crate::arguments::{Answer, Arguments, answers};
use crate::mongodb_exception;

/// A `$fill` stage.
pub type Fill = Stage<FillState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Fill`.
pub struct FillState {
    partition_by: Value,
    partition_by_fields: Vec<String>,
    sort_by: PhpArray,
    output: Arc<Shared<FillOutputState>>,
}

impl Default for FillState {
    fn default() -> Self {
        Self {
            partition_by: Value::Null,
            partition_by_fields: Vec::new(),
            sort_by: PhpArray::new(),
            output: Shared::new(FillOutputState::default()),
        }
    }
}

/// `$expression instanceof Expr ? $expression->getExpression() :
/// $expression`.
pub(super) fn expression_of(value: &Value) -> Result<Value, Thrown> {
    Expr::of(value).map_or_else(
        || Ok(value.clone()),
        |expr| expr.get_expression().map(Value::Array),
    )
}

/// `sortBy($fieldName, $order)` of `$fill` and `$setWindowFields`: adds the
/// fields.
pub(super) fn add_sort(sort_by: &mut PhpArray, field: &Value, order: Value) -> Result<(), Thrown> {
    let order = if order.is_null() {
        Value::Int(1)
    } else {
        order
    };
    for (field, order) in sort_fields(field, order, &[])?.iter() {
        sort_by.insert(field.clone(), order.clone());
    }
    Ok(())
}

impl StageState for FillState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Fill";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let output = super::AnyStage::expression(&*self.output, builder)?.unwrap_or_default();
        let mut params = php_array! { "output" => StdClass::object(output) };
        if self.partition_by.is_truthy() {
            params.insert("partitionBy", expression_of(&self.partition_by)?);
        }
        if !self.partition_by_fields.is_empty() {
            params.insert(
                "partitionByFields",
                PhpArray::list(self.partition_by_fields.iter().map(|f| f.as_str().into())).into(),
            );
        }
        if !self.sort_by.is_empty() {
            params.insert("sortBy", StdClass::object(self.sort_by.clone()));
        }
        stage("$fill", StdClass::object(params))
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "partitionBy" => stage.partition_by(a.value(0)),
            "partitionByFields" => stage.partition_by_fields(a.strings(0)),
            "sortBy" => stage.sort_by(a.value(0), a.value(1)),
            "output" => stage.output(),
        })
    }
}

impl Stage<FillState> {
    /// `partitionBy($expression)`: the value that makes the groups.
    #[must_use]
    pub fn partition_by(&self, expression: impl Into<Value>) -> Self {
        self.update(|state| state.partition_by = expression.into())
    }

    /// `partitionByFields(...$fields)`: the fields that make the groups.
    #[must_use]
    pub fn partition_by_fields(&self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.update(|state| {
            state.partition_by_fields = fields.into_iter().map(Into::into).collect();
        })
    }

    /// `sortBy($fieldName, $order)`: a field and its order, or an array of
    /// both and `Value::Null`.
    #[must_use]
    pub fn sort_by(&self, field_name: impl Into<Value>, order: impl Into<Value>) -> Self {
        self.try_update(|state, _| add_sort(&mut state.sort_by, &field_name.into(), order.into()))
    }

    /// `output()`: the fields to fill.
    pub fn output(&self) -> FillOutput {
        let output = self.state().output.clone();
        self.part(&output)
    }
}

/// The output of a `$fill` stage.
pub type FillOutput = Stage<FillOutputState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Fill\Output`.
#[derive(Debug, Default)]
pub struct FillOutputState {
    current_field: Option<String>,
    output: PhpArray,
}

impl StageState for FillOutputState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Fill\\Output";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        Ok(Some(self.output.clone()))
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "partitionBy" => stage.partition_by(a.value(0)),
            "partitionByFields" => stage.partition_by_fields(a.strings(0)),
            "sortBy" => stage.sort_by(a.value(0), a.value(1)),
            "field" => stage.field(&a.string(0)),
            "linear" => stage.linear(),
            "locf" => stage.locf(),
            "value" => stage.value(a.value(0)),
        })
    }
}

impl Stage<FillOutputState> {
    /// [`Stage::partition_by`] of the `$fill` stage.
    pub fn partition_by(&self, expression: impl Into<Value>) -> Fill {
        self.parent::<FillState>().partition_by(expression)
    }

    /// [`Stage::partition_by_fields`] of the `$fill` stage.
    pub fn partition_by_fields(&self, fields: impl IntoIterator<Item = impl Into<String>>) -> Fill {
        self.parent::<FillState>().partition_by_fields(fields)
    }

    /// [`Stage::sort_by`] of the `$fill` stage.
    pub fn sort_by(&self, field_name: impl Into<Value>, order: impl Into<Value>) -> Fill {
        self.parent::<FillState>().sort_by(field_name, order)
    }

    /// `field($fieldName)`: the field for the next method.
    #[must_use]
    pub fn field(&self, field_name: &str) -> Self {
        self.update(|state| state.current_field = Some(field_name.to_owned()))
    }

    /// `linear()`: values on a line between the known ones.
    #[must_use]
    pub fn linear(&self) -> Self {
        self.set("linear", |_| Ok(php_array! { "method" => "linear" }))
    }

    /// `locf()`: the last known value.
    #[must_use]
    pub fn locf(&self) -> Self {
        self.set("locf", |_| Ok(php_array! { "method" => "locf" }))
    }

    /// `value($expression)`: this value.
    #[must_use]
    pub fn value(&self, expression: impl Into<Value>) -> Self {
        let expression = expression.into();
        self.set("value", |_| {
            Ok(php_array! { "value" => expression_of(&expression)? })
        })
    }

    fn set(&self, method: &str, output: impl FnOnce(&Builder) -> Result<PhpArray, Thrown>) -> Self {
        self.try_update(|state, builder| {
            let field = current_field(
                state.current_field.as_deref(),
                FillOutputState::CLASS,
                method,
            )?;
            let output = output(builder)?;
            state.output.insert(field, output.into());
            Ok(())
        })
    }
}

/// `requiresCurrentField($method)`.
pub(super) fn current_field(field: Option<&str>, class: &str, method: &str) -> Result<Key, Thrown> {
    match field {
        Some(field) if !field.is_empty() && field != "0" => Ok(Key::from(field)),
        _ => Err(mongodb_exception::logic(format!(
            "{class}::{method} requires setting a current field using field()."
        ))),
    }
}

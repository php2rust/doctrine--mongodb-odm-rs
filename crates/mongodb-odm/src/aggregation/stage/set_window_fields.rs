//! `$setWindowFields` and its output.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/SetWindowFields.php src/Aggregation/Stage/SetWindowFields/Output.php src/Aggregation/Operator/ProvidesWindowOperators.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};

use super::fill::{add_sort, current_field, expression_of};
use super::{Builder, Expr, Operate, Shared, Stage, StageState, WithExpr, call_expr, stage};
use crate::arguments::{Answer, Arguments, answers};

/// A `$setWindowFields` stage.
pub type SetWindowFields = Stage<SetWindowFieldsState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\SetWindowFields`.
pub struct SetWindowFieldsState {
    partition_by: Value,
    sort_by: PhpArray,
    output: Arc<Shared<WindowOutputState>>,
}

impl SetWindowFieldsState {
    /// The constructor.
    pub fn new(builder: &Builder) -> Self {
        Self {
            partition_by: Value::Null,
            sort_by: PhpArray::new(),
            output: Shared::new(WindowOutputState {
                expr: builder.expr(),
                current_field: None,
                windows: PhpArray::new(),
            }),
        }
    }
}

impl StageState for SetWindowFieldsState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\SetWindowFields";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let output = super::AnyStage::expression(&*self.output, builder)?.unwrap_or_default();
        let mut params = php_array! { "output" => StdClass::object(output) };
        if self.partition_by.is_truthy() {
            params.insert("partitionBy", expression_of(&self.partition_by)?);
        }
        if !self.sort_by.is_empty() {
            params.insert("sortBy", StdClass::object(self.sort_by.clone()));
        }
        stage("$setWindowFields", StdClass::object(params))
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "partitionBy" => stage.partition_by(a.value(0)),
            "sortBy" => stage.sort_by(a.value(0), a.value(1)),
            "output" => stage.output(),
        })
    }
}

impl Stage<SetWindowFieldsState> {
    /// `partitionBy($expression)`: the value that makes the groups.
    #[must_use]
    pub fn partition_by(&self, expression: impl Into<Value>) -> Self {
        self.update(|state| state.partition_by = expression.into())
    }

    /// `sortBy($fieldName, $order)`: a field and its order, or an array of
    /// both and `Value::Null`.
    #[must_use]
    pub fn sort_by(&self, field_name: impl Into<Value>, order: impl Into<Value>) -> Self {
        self.try_update(|state, _| add_sort(&mut state.sort_by, &field_name.into(), order.into()))
    }

    /// `output()`: the fields to add.
    pub fn output(&self) -> WindowOutput {
        let output = self.state().output.clone();
        self.part(&output)
    }
}

/// The output of a `$setWindowFields` stage.
pub type WindowOutput = Stage<WindowOutputState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\SetWindowFields\Output`.
#[derive(Debug)]
pub struct WindowOutputState {
    expr: Expr,
    current_field: Option<String>,
    windows: PhpArray,
}

impl StageState for WindowOutputState {
    const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\SetWindowFields\\Output";

    /// `array_merge_recursive()` of the operators and the windows.
    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut output = self.expr.get_expression()?;
        for (field, window) in self.windows.iter() {
            let window = php_array! { "window" => window.clone() };
            match output.get_mut(field) {
                Some(Value::Array(operator)) => {
                    *operator = PhpArray::merge(&[operator, &window]);
                }
                _ => {
                    output.insert(field.clone(), StdClass::object(window));
                }
            }
        }
        Ok(Some(output))
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        let known = answers!(method, {
            "partitionBy" => stage.partition_by(a.value(0)),
            "sortBy" => stage.sort_by(a.value(0), a.value(1)),
            "field" => stage.field(&a.string(0)),
            "window" => stage.window(a.value(0), a.value(1), a.optional_string(2).as_deref()),
        });
        known.or_else(|| call_expr(stage, method, arguments))
    }
}

impl WithExpr for WindowOutputState {
    fn expr(&self) -> &Expr {
        &self.expr
    }
}

impl Stage<WindowOutputState> {
    /// [`Stage::partition_by`] of the `$setWindowFields` stage.
    pub fn partition_by(&self, expression: impl Into<Value>) -> SetWindowFields {
        self.parent::<SetWindowFieldsState>()
            .partition_by(expression)
    }

    /// [`Stage::sort_by`] of the `$setWindowFields` stage.
    pub fn sort_by(
        &self,
        field_name: impl Into<Value>,
        order: impl Into<Value>,
    ) -> SetWindowFields {
        self.parent::<SetWindowFieldsState>()
            .sort_by(field_name, order)
    }

    /// `field($fieldName)`: the field for the next operator and window.
    #[must_use]
    pub fn field(&self, field_name: &str) -> Self {
        self.update(|state| state.current_field = Some(field_name.to_owned()))
            .operate("field", vec![field_name.into()])
    }

    /// `window($documents, $range, $unit)`: the limits of the window, each
    /// an array of two values or `Value::Null`.
    #[must_use]
    pub fn window(
        &self,
        documents: impl Into<Value>,
        range: impl Into<Value>,
        unit: Option<&str>,
    ) -> Self {
        self.try_update(|state, _| {
            let field = current_field(
                state.current_field.as_deref(),
                WindowOutputState::CLASS,
                "window",
            )?;
            let mut window = PhpArray::new();
            for (name, value) in [("documents", documents.into()), ("range", range.into())] {
                if !value.is_null() {
                    window.insert(name, value);
                }
            }
            if let Some(unit) = unit {
                window.insert("unit", unit.into());
            }
            state.windows.insert(field, StdClass::object(window));
            Ok(())
        })
    }
}

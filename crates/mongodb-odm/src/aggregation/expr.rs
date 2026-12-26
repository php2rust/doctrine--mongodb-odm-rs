//! `Expr`: an aggregation expression.
//!
//! The operators are the methods of [`ExpressionOperators`],
//! [`AccumulatorOperators`] and [`WindowOperators`].
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Expr.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value, php_array};

use super::operators::{self, AccumulatorOperators, ExpressionOperators, Operate, WindowOperators};
use crate::arguments::{Answer, Arguments};
use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::ClassMetadata;
use crate::persisters::document_persister::DocumentPersister;
use crate::poison::IgnorePoison;
use crate::{mongodb_exception, types, util};

const CLASS: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Expr";

/// `Doctrine\ODM\MongoDB\Aggregation\Expr`.
#[derive(Clone)]
pub struct Expr(Arc<ExprObject>);

struct ExprObject {
    dm: Arc<DocumentManager>,
    class: Arc<ClassMetadata>,
    state: Mutex<State>,
    this: Weak<Self>,
}

#[derive(Debug, Default)]
struct State {
    expr: PhpArray,
    current_field: Option<Key>,
    switch_branch: Option<PhpArray>,
    error: Option<Thrown>,
}

impl State {
    /// `$this->expr[$this->currentField]`, or `$this->expr` without a field.
    fn target(&mut self) -> &mut PhpArray {
        match &self.current_field {
            Some(field) => util::sub_array(&mut self.expr, field),
            None => &mut self.expr,
        }
    }

    /// `requiresSwitchStatement($method)`.
    fn require_switch(&mut self, method: &str) -> Result<&mut PhpArray, Thrown> {
        let expression = match &self.current_field {
            Some(field) => self.expr.get_mut(field).and_then(|value| match value {
                Value::Array(array) => Some(array),
                _ => None,
            }),
            None => Some(&mut self.expr),
        };
        match expression.and_then(|array| array.get_mut(&Key::from("$switch"))) {
            Some(Value::Array(switch)) => Ok(switch),
            _ => Err(bad_method_call(format!(
                "{CLASS}::{method} requires a valid switch statement (call switch() first)."
            ))),
        }
    }
}

fn bad_method_call(message: String) -> Thrown {
    Thrown::new("BadMethodCallException", message, 0)
}

impl fmt::Debug for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl fmt::Debug for ExprObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Expr")
            .field("class", &self.class.name())
            .field("state", &*self.state.lock().ignore_poison())
            .finish_non_exhaustive()
    }
}

impl Expr {
    /// `new Expr($dm, $class)`.
    pub fn new(dm: Arc<DocumentManager>, class: Arc<ClassMetadata>) -> Self {
        Self(Arc::new_cyclic(|this| ExprObject {
            dm,
            class,
            state: Mutex::default(),
            this: this.clone(),
        }))
    }

    /// The expression behind a value, when it is one.
    pub fn of(value: &Value) -> Option<Self> {
        value
            .as_object()?
            .downcast_ref::<ExprObject>()?
            .this
            .upgrade()
            .map(Self)
    }

    /// `expr()`: a new expression for the same class.
    #[must_use]
    pub fn expr(&self) -> Self {
        Self::new(self.0.dm.clone(), self.0.class.clone())
    }

    /// `getExpression()`.
    ///
    /// # Errors
    ///
    /// What a method that built the expression threw.
    pub fn get_expression(&self) -> Result<PhpArray, Thrown> {
        let state = self.state();
        state
            .error
            .as_ref()
            .map_or_else(|| Ok(state.expr.clone()), |error| Err(error.clone()))
    }

    /// `Expr::convertExpression($expression)`: the expressions in a value,
    /// also in arrays, as arrays.
    ///
    /// # Errors
    ///
    /// As [`Self::get_expression`].
    pub fn convert_expression(expression: &Value) -> Result<Value, Thrown> {
        if let Value::Array(array) = expression {
            return map_array(array, Self::convert_expression);
        }
        Self::of(expression).map_or_else(
            || Ok(expression.clone()),
            |expr| expr.get_expression().map(Value::Array),
        )
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().ignore_poison()
    }

    fn persister(&self) -> Result<Arc<DocumentPersister>, Thrown> {
        self.0
            .dm
            .get_unit_of_work()
            .get_document_persister(self.0.class.name())
    }

    /// `prepareArgument($expression)`.
    fn prepare_argument(&self, expression: &Value) -> Result<Value, Thrown> {
        if let Value::Array(array) = expression {
            return map_array(array, |value| self.prepare_argument(value));
        }
        if let Some(expr) = Self::of(expression) {
            return expr.get_expression().map(Value::Array);
        }
        prepare_field_reference(expression, || self.persister())?
            .map_or_else(|| types::convert_php_to_database_value(expression), Ok)
    }

    fn prepare_arguments(&self, arguments: &[Value]) -> Result<PhpArray, Thrown> {
        arguments
            .iter()
            .map(|argument| self.prepare_argument(argument))
            .collect::<Result<Vec<_>, _>>()
            .map(PhpArray::list)
    }

    /// Calls the PHP method `method` when it is one that changes the
    /// expression; `None` for another name.
    pub(super) fn apply(&self, method: &str, arguments: &[Value]) -> Option<Result<(), Thrown>> {
        if let Some((operator, argument)) = operators::operator(method, arguments) {
            return Some(self.prepare_argument(&argument).map(|argument| {
                self.state().target().insert(operator, argument);
            }));
        }
        let first = || Arguments(arguments).value(0);
        Some(match method.to_ascii_lowercase().as_str() {
            "field" => self.set_field(&Arguments(arguments).string(0)),
            "expression" => self.set_expression(&first()),
            "addand" => self.append("$and", arguments),
            "addor" => self.append("$or", arguments),
            "switch" => {
                self.state()
                    .target()
                    .insert("$switch", PhpArray::new().into());
                Ok(())
            }
            "case" => self.start_case(first()),
            "then" => self.end_case(first()),
            "default" => self.set_default(&first()),
            _ => return None,
        })
    }

    fn set_field(&self, field_name: &str) -> Result<(), Thrown> {
        let field = self.persister()?.prepare_field_name(field_name)?;
        self.state().current_field =
            (!field.is_empty() && field != "0").then(|| Key::from(field.as_str()));
        Ok(())
    }

    fn set_expression(&self, value: &Value) -> Result<(), Thrown> {
        let Some(field) = self.state().current_field.clone() else {
            return Err(mongodb_exception::logic(format!(
                "{CLASS}::expression requires setting a current field using field()."
            )));
        };
        let value = self.prepare_argument(value)?;
        self.state().expr.insert(field, value);
        Ok(())
    }

    #[expect(
        clippy::significant_drop_tightening,
        reason = "what the guard gives is used to the end"
    )]
    fn append(&self, operator: &str, arguments: &[Value]) -> Result<(), Thrown> {
        let arguments = self.prepare_arguments(arguments)?;
        let mut state = self.state();
        let list = util::sub_array(&mut state.expr, &Key::from(operator));
        *list = PhpArray::merge(&[list, &arguments]);
        Ok(())
    }

    fn start_case(&self, expression: Value) -> Result<(), Thrown> {
        let mut state = self.state();
        state.require_switch("case")?;
        state.switch_branch = Some(php_array! { "case" => expression });
        Ok(())
    }

    #[expect(
        clippy::significant_drop_tightening,
        reason = "what the guard gives is used to the end"
    )]
    fn end_case(&self, expression: Value) -> Result<(), Thrown> {
        let Some(mut branch) = self.state().switch_branch.take() else {
            return Err(bad_method_call(format!(
                "{CLASS}::then requires a valid case statement (call case() first)."
            )));
        };
        branch.insert("then", expression);
        let branch = self.prepare_argument(&Value::Array(branch))?;
        let mut state = self.state();
        let switch = util::sub_array(state.target(), &Key::from("$switch"));
        util::push(util::sub_array(switch, &Key::from("branches")), branch)
    }

    fn set_default(&self, expression: &Value) -> Result<(), Thrown> {
        self.state().require_switch("default")?;
        let expression = self.prepare_argument(expression)?;
        self.state()
            .require_switch("default")?
            .insert("default", expression);
        Ok(())
    }

    /// Keeps the first error of the methods that build the expression.
    pub(super) fn fail(&self, error: Thrown) {
        self.state().error.get_or_insert(error);
    }
}

/// `array_map($function, $array)` with a function that can throw; the keys
/// stay.
pub(super) fn map_array(
    array: &PhpArray,
    function: impl Fn(&Value) -> Result<Value, Thrown>,
) -> Result<Value, Thrown> {
    let mut mapped = PhpArray::new();
    for (key, value) in array.iter() {
        mapped.insert(key.clone(), function(value)?);
    }
    Ok(Value::Array(mapped))
}

/// `'$' . $persister->prepareFieldName(substr($expression, 1))` for a string
/// that starts with `$`; `None` for another value.
pub(super) fn prepare_field_reference(
    expression: &Value,
    persister: impl FnOnce() -> Result<Arc<DocumentPersister>, Thrown>,
) -> Result<Option<Value>, Thrown> {
    let Value::String(string) = expression else {
        return Ok(None);
    };
    let Some(name) = string.as_bytes().strip_prefix(b"$") else {
        return Ok(None);
    };
    let name = persister()?.prepare_field_name(&String::from_utf8_lossy(name))?;
    Ok(Some(format!("${name}").into()))
}

impl Operate for Expr {
    fn operate(&self, method: &str, arguments: Vec<Value>) -> Self {
        if let Some(Err(error)) = self.apply(method, &arguments) {
            self.fail(error);
        }
        self.clone()
    }
}

impl AccumulatorOperators for Expr {}
impl WindowOperators for Expr {}
impl ExpressionOperators for Expr {}

impl PhpObject for ExprObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Answer {
        let this = Expr(self.this.upgrade()?);
        if let Some(result) = this.apply(name, arguments) {
            return Some(result.map(|()| this.into()));
        }
        Some(match name.to_ascii_lowercase().as_str() {
            "getexpression" => this.get_expression().map(Value::Array),
            "expr" => Ok(this.expr().into()),
            "convertexpression" => Expr::convert_expression(&Arguments(arguments).value(0)),
            _ => return None,
        })
    }
}

impl From<Expr> for Value {
    fn from(expr: Expr) -> Self {
        Self::Object(expr.0)
    }
}

impl From<&Expr> for Value {
    fn from(expr: &Expr) -> Self {
        expr.clone().into()
    }
}

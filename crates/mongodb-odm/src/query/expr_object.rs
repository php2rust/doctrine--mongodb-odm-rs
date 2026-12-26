//! A query expression as a PHP object, whose methods can be called by
//! their PHP names.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};

use super::expr::{CLASS, Expr};
use crate::arguments::{Answer, Arguments};
use crate::poison::IgnorePoison;
use crate::{iterator, util};

/// An [`Expr`] as a value.
pub(super) struct ExprObject {
    expr: Mutex<Expr>,
    this: Weak<Self>,
}

impl ExprObject {
    fn value(expr: Expr) -> Value {
        Value::Object(Arc::new_cyclic(|this| Self {
            expr: Mutex::new(expr),
            this: this.clone(),
        }))
    }

    fn lock(&self) -> MutexGuard<'_, Expr> {
        self.expr.lock().ignore_poison()
    }

    /// The expression of an object.
    pub(super) fn change<T>(object: &Value, change: impl FnOnce(&mut Expr) -> T) -> Option<T> {
        let object = object.as_object()?.downcast_ref::<Self>()?;
        Some(change(&mut object.lock()))
    }

    /// A copy of the expression.
    pub(super) fn expr(&self) -> Expr {
        self.lock().clone()
    }
}

/// `$expr->getQuery()`, for a value that is an expression.
pub fn expression_query(value: &Value) -> Option<Result<PhpArray, Thrown>> {
    ExprObject::change(value, |expr| expr.get_query())
}

impl fmt::Debug for ExprObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.lock().fmt(f)
    }
}

impl PhpObject for ExprObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Answer {
        let this = self.this.upgrade()?;
        let result = self.lock().call(name, arguments)?;
        Some(result.map(|value| value.unwrap_or(Value::Object(this))))
    }
}

impl From<Expr> for Value {
    fn from(expr: Expr) -> Self {
        ExprObject::value(expr)
    }
}

impl From<&Expr> for Value {
    fn from(expr: &Expr) -> Self {
        expr.clone().into()
    }
}

impl From<&mut Expr> for Value {
    fn from(expr: &mut Expr) -> Self {
        expr.clone().into()
    }
}

fn document(arguments: &Arguments<'_>) -> Result<Object, Thrown> {
    let value = arguments.value(0);
    value.as_object().cloned().ok_or_else(|| {
        Thrown::new(
            "TypeError",
            format!(
                "Argument #1 ($document) must be of type object, {} given",
                value.debug_type()
            ),
            0,
        )
    })
}

impl Expr {
    /// Calls the PHP method `method`: `None` for an unknown name,
    /// `Ok(None)` for a method that gives the expression itself.
    pub(crate) fn call(
        &mut self,
        method: &str,
        arguments: &[Value],
    ) -> Option<Result<Option<Value>, Thrown>> {
        let a = Arguments(arguments);
        match method.to_ascii_lowercase().as_str() {
            "getquery" => return Some(self.get_query().map(|query| Some(query.into()))),
            "getnewobj" => return Some(self.get_new_obj().map(|new_obj| Some(new_obj.into()))),
            "getcurrentfield" => {
                return Some(Ok(Some(util::nullable(self.get_current_field()))));
            }
            "references" | "includesreferenceto" => match document(&a) {
                Ok(document) if method.eq_ignore_ascii_case("references") => {
                    self.references(&document);
                }
                Ok(document) => {
                    self.includes_reference_to(&document);
                }
                Err(error) => return Some(Err(error)),
            },
            "setnewobj" => {
                self.set_new_obj(a.array(0));
            }
            "setquery" => {
                self.set_query(a.array(0));
            }
            name => {
                if !self.call_criterion(name, a) && !self.call_update(name, a) {
                    return None;
                }
            }
        }
        Some(self.take_error().map_or(Ok(None), Err))
    }

    /// The methods that change the query; `false` for another name.
    fn call_criterion(&mut self, name: &str, a: Arguments<'_>) -> bool {
        match name {
            "addand" => self.add_and(a.rest(0)),
            "addnor" => self.add_nor(a.rest(0)),
            "addor" => self.add_or(a.rest(0)),
            "all" => self.all(a.array(0)),
            "bitsallclear" => self.bits_all_clear(a.value(0)),
            "bitsallset" => self.bits_all_set(a.value(0)),
            "bitsanyclear" => self.bits_any_clear(a.value(0)),
            "bitsanyset" => self.bits_any_set(a.value(0)),
            "casesensitive" => self.case_sensitive(a.bool(0, false)),
            "comment" => self.comment(&a.string(0)),
            "diacriticsensitive" => self.diacritic_sensitive(a.bool(0, false)),
            "elemmatch" => self.elem_match(a.value(0)),
            "equals" => self.equals(a.value(0)),
            "exists" => self.exists(a.bool(0, false)),
            "field" => self.field(&a.string(0)),
            "geointersects" => self.geo_intersects(a.value(0)),
            "geowithin" => self.geo_within(a.value(0)),
            "geowithinbox" => self.geo_within_box(a.float(0), a.float(1), a.float(2), a.float(3)),
            "geowithincenter" => self.geo_within_center(a.float(0), a.float(1), a.float(2)),
            "geowithincentersphere" => {
                self.geo_within_center_sphere(a.float(0), a.float(1), a.float(2))
            }
            "geowithinpolygon" => self.geo_within_polygon(a.rest(0)),
            "gt" => self.gt(a.value(0)),
            "gte" => self.gte(a.value(0)),
            "in" => self.r#in(&a.array(0)),
            "language" => self.language(&a.string(0)),
            "lt" => self.lt(a.value(0)),
            "lte" => self.lte(a.value(0)),
            "mod" => self.r#mod(a.value(0), a.0.get(1).cloned().unwrap_or(Value::Int(0))),
            "near" => self.near(
                a.value(0),
                a.value(1),
                a.optional_float(2),
                a.optional_float(3),
            ),
            "nearsphere" => self.near_sphere(
                a.value(0),
                a.value(1),
                a.optional_float(2),
                a.optional_float(3),
            ),
            "not" => self.not(a.value(0)),
            "notequal" => self.not_equal(a.value(0)),
            "notin" => self.not_in(&a.array(0)),
            "operator" => self.operator(&a.string(0), a.value(1)),
            "range" => self.range(a.value(0), a.value(1)),
            "size" => self.size(a.int(0)),
            "text" => self.text(&a.string(0)),
            "type" => self.r#type(a.value(0)),
            "where" => self.r#where(a.value(0)),
            _ => return false,
        };
        true
    }

    /// The methods that change the update; `false` for another name.
    fn call_update(&mut self, name: &str, a: Arguments<'_>) -> bool {
        match name {
            "addtoset" => self.add_to_set(a.value(0)),
            "bitand" => self.bit_and(a.int(0)),
            "bitor" => self.bit_or(a.int(0)),
            "bitxor" => self.bit_xor(a.int(0)),
            "currentdate" => {
                self.current_date(&a.optional_string(0).unwrap_or_else(|| "date".to_owned()))
            }
            "each" => self.each(a.array(0)),
            "inc" => self.inc(a.value(0)),
            "max" => self.max(a.value(0)),
            "min" => self.min(a.value(0)),
            "mul" => self.mul(a.value(0)),
            "popfirst" => self.pop_first(),
            "poplast" => self.pop_last(),
            "position" => self.position(a.int(0)),
            "pull" => self.pull(a.value(0)),
            "pullall" => self.pull_all(a.array(0)),
            "push" => self.push(a.value(0)),
            "rename" => self.rename(&a.string(0)),
            "set" => self.set(a.value(0), a.bool(1, true)),
            "setoninsert" => self.set_on_insert(a.value(0)),
            "slice" => self.slice(a.int(0)),
            "sort" => self.sort(&match a.value(0) {
                Value::Array(fields) => fields,
                field => {
                    let mut fields = PhpArray::new();
                    let field = iterator::key_of(&field).unwrap_or_else(|_| "".into());
                    fields.insert(field, a.value(1));
                    fields
                }
            }),
            "unsetfield" => self.unset_field(),
            _ => return false,
        };
        true
    }
}

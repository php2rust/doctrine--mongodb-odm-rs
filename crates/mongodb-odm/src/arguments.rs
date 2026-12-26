//! The arguments of a method that PHP calls by its name, and the argument
//! lists of PHP's variadic methods.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, ops};

use crate::util;

/// What a method called by its name gives: `None` when there is no such
/// method.
pub(crate) type Answer = Option<Result<Value, Thrown>>;

/// The arguments of a call (`func_get_args()`).
#[derive(Clone, Copy)]
pub(crate) struct Arguments<'a>(pub(crate) &'a [Value]);

impl Arguments<'_> {
    /// The argument, or `null`.
    pub(crate) fn value(&self, index: usize) -> Value {
        self.0.get(index).cloned().unwrap_or_default()
    }

    /// The argument when it was given and is not `null`.
    fn given(&self, index: usize) -> Option<&Value> {
        self.0.get(index).filter(|value| !value.is_null())
    }

    /// A `string` argument.
    pub(crate) fn string(&self, index: usize) -> String {
        self.optional_string(index).unwrap_or_default()
    }

    /// A `?string` argument.
    pub(crate) fn optional_string(&self, index: usize) -> Option<String> {
        self.given(index).and_then(|value| util::lossy(value).ok())
    }

    /// An `int` argument.
    pub(crate) fn int(&self, index: usize) -> i64 {
        self.optional_int(index).unwrap_or_default()
    }

    /// An `?int` argument.
    pub(crate) fn optional_int(&self, index: usize) -> Option<i64> {
        self.given(index).map(ops::to_int)
    }

    /// A `float` argument.
    pub(crate) fn float(&self, index: usize) -> f64 {
        self.optional_float(index).unwrap_or_default()
    }

    /// A `?float` argument.
    pub(crate) fn optional_float(&self, index: usize) -> Option<f64> {
        self.given(index).map(ops::to_float)
    }

    /// A `bool` argument with its default value.
    pub(crate) fn bool(&self, index: usize, default: bool) -> bool {
        self.0.get(index).map_or(default, Value::is_truthy)
    }

    /// An `array` argument.
    pub(crate) fn array(&self, index: usize) -> PhpArray {
        match self.0.get(index) {
            Some(Value::Array(array)) => array.clone(),
            _ => PhpArray::new(),
        }
    }

    /// The variadic arguments from an index on.
    pub(crate) fn rest(&self, from: usize) -> Vec<Value> {
        self.0.get(from..).unwrap_or_default().to_vec()
    }

    /// The variadic `string` arguments from an index on.
    pub(crate) fn strings(&self, from: usize) -> Vec<String> {
        self.rest(from)
            .iter()
            .filter_map(|value| util::lossy(value).ok())
            .collect()
    }
}

/// The argument list of a variadic PHP method: a tuple of values of any
/// type, an array or a vector.
///
/// ```ignore
/// expr.add(("$price", "$fee", 5));
/// expr.concat(["$first", "$last"]);
/// ```
pub trait IntoArguments {
    /// The arguments, in order.
    fn into_arguments(self) -> Vec<Value>;
}

impl<T: Into<Value>> IntoArguments for Vec<T> {
    fn into_arguments(self) -> Vec<Value> {
        self.into_iter().map(Into::into).collect()
    }
}

impl<T: Into<Value>, const N: usize> IntoArguments for [T; N] {
    fn into_arguments(self) -> Vec<Value> {
        self.into_iter().map(Into::into).collect()
    }
}

macro_rules! tuple_arguments {
    ($($name:ident $index:tt),+) => {
        impl<$($name: Into<Value>),+> IntoArguments for ($($name,)+) {
            fn into_arguments(self) -> Vec<Value> {
                vec![$(self.$index.into()),+]
            }
        }
    };
}

tuple_arguments!(A 0);
tuple_arguments!(A 0, B 1);
tuple_arguments!(A 0, B 1, C 2);
tuple_arguments!(A 0, B 1, C 2, D 3);
tuple_arguments!(A 0, B 1, C 2, D 3, E 4);
tuple_arguments!(A 0, B 1, C 2, D 3, E 4, F 5);

/// The result of a typed method, as the value that PHP sees.
pub(crate) trait IntoAnswer {
    /// The value, or what the method threw.
    fn into_answer(self) -> Result<Value, Thrown>;
}

impl IntoAnswer for Value {
    fn into_answer(self) -> Result<Value, Thrown> {
        Ok(self)
    }
}

impl IntoAnswer for PhpArray {
    fn into_answer(self) -> Result<Value, Thrown> {
        Ok(Value::Array(self))
    }
}

impl IntoAnswer for String {
    fn into_answer(self) -> Result<Value, Thrown> {
        Ok(self.into())
    }
}

impl<T: IntoAnswer> IntoAnswer for Result<T, Thrown> {
    fn into_answer(self) -> Result<Value, Thrown> {
        self?.into_answer()
    }
}

/// `match` on a PHP method name, in any case: each arm calls the typed
/// method; `None` for another name.
macro_rules! answers {
    ($method:expr, { $($name:literal => $result:expr,)* }) => {{
        let method: &str = $method;
        let _ = method;
        $(
            if method.eq_ignore_ascii_case($name) {
                return Some($crate::arguments::IntoAnswer::into_answer($result));
            }
        )*
        None
    }};
}
pub(crate) use answers;

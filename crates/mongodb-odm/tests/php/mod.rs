//! A small runtime for the tests: PHP values with PHP's names. The tests
//! that upstream writes against dynamic PHP objects read here as they do
//! there: `user.call("setUsername", args!["jon"])?`, `user.get("id")?`.
//! Every method call goes through the names that PHP code uses.
//!
//! Upstream: none

#![allow(
    dead_code,
    unused_macros,
    unused_imports,
    reason = "the runtime has what PHP has, not only what the tests use today"
)]

pub mod assertions;
pub mod bases;
pub mod child_classes;
pub mod classes;
pub mod console;
pub mod exceptions;
pub mod functions;
pub mod library;
pub mod mocks;
pub mod natives;
pub mod objects;
pub mod test_case;

pub use assertions::*;
pub use classes::*;
pub use exceptions::*;
pub use functions::*;
pub use natives::{call_static, new};
use php2rs_compatibility_tools::value::iteration::{Keys, foreach};
use php2rs_compatibility_tools::value::object::{Closure, StdClass, to_array};
pub use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpString, Thrown, Value, ops};
use php2rs_doctrine_persistence::php_reflection;
pub use test_case::{Case, TestClass, database, run, run_with};

/// What a PHP function gives: a value, or what it throws.
pub type R<T = Value> = Result<T, Thrown>;

/// A Rust value as the PHP value it stands for.
pub trait ToValue {
    fn to_value(&self) -> Value;
}

macro_rules! to_value {
    ($($type:ty: |$value:ident| $body:expr;)*) => {
        $(impl ToValue for $type {
            fn to_value(&self) -> Value {
                let $value = self;
                $body
            }
        })*
    };
}

to_value! {
    Value: |value| value.clone();
    str: |value| Value::from(value);
    String: |value| Value::from(value.as_str());
    i32: |value| Value::Int(i64::from(*value));
    i64: |value| Value::Int(*value);
    usize: |value| Value::Int(i64::try_from(*value).unwrap());
    f64: |value| Value::Float(*value);
    bool: |value| Value::Bool(*value);
    PhpArray: |value| Value::Array(value.clone());
    Object: |value| Value::Object(value.clone());
    Vec<Value>: |value| Value::Array(PhpArray::list(value.iter().cloned()));
    PhpString: |value| Value::String(value.clone());
    Vec<u8>: |value| Value::String(PhpString::from(value.clone()));
}

impl<T: ToValue + ?Sized> ToValue for &T {
    fn to_value(&self) -> Value {
        (**self).to_value()
    }
}

impl<T: ToValue> ToValue for Option<T> {
    fn to_value(&self) -> Value {
        self.as_ref().map_or(Value::Null, ToValue::to_value)
    }
}

/// The arguments of a call.
macro_rules! args {
    ($($value:expr),* $(,)?) => {
        &[$($crate::php::ToValue::to_value(&$value)),*]
    };
}
pub(crate) use args;

/// An array: `array![1, 2]`, or `array! { "key" => value }`.
macro_rules! array {
    () => { $crate::php::Value::Array($crate::php::PhpArray::new()) };
    ($($key:expr => $value:expr),+ $(,)?) => {{
        let mut array = $crate::php::PhpArray::new();
        $(array.insert(
            $crate::php::key(&$key),
            $crate::php::ToValue::to_value(&$value),
        );)+
        $crate::php::Value::Array(array)
    }};
    ($($value:expr),+ $(,)?) => {
        $crate::php::Value::Array($crate::php::PhpArray::list([
            $($crate::php::ToValue::to_value(&$value)),+
        ]))
    };
}
pub(crate) use array;

/// The named arguments of an attribute.
macro_rules! named {
    ($($key:ident: $value:expr),* $(,)?) => {{
        #[allow(unused_mut, reason = "an attribute can have no arguments")]
        let mut array = $crate::php::PhpArray::new();
        $(array.insert(stringify!($key).trim_start_matches("r#"), $crate::php::ToValue::to_value(&$value));)*
        array
    }};
}
pub(crate) use named;

/// An array key as PHP converts it.
pub fn key(value: &dyn ToValue) -> Key {
    match value.to_value() {
        Value::Int(int) => Key::Int(int),
        Value::Bool(bool) => Key::Int(i64::from(bool)),
        Value::Float(float) => Key::Int(ops::float_to_int(float)),
        other => Key::from(text(&other).as_str()),
    }
}

/// `(string) $value`, for text.
pub fn text(value: &Value) -> String {
    match value {
        Value::Object(object) if object.to_php_string().is_none() => {
            match object.call_method("__toString", &[]) {
                Some(Ok(text)) => self::text(&text),
                _ => panic!("{} cannot be converted to string", object.class()),
            }
        }
        _ => ops::to_string(value)
            .unwrap()
            .to_string_lossy()
            .into_owned(),
    }
}

/// `throw new Error($message)`.
pub fn error<T>(message: impl Into<String>) -> R<T> {
    Err(Thrown::new("Error", message.into(), 0))
}

/// One step into a value that is written: `->name`, `[key]` or `[]`.
#[derive(Debug, Clone)]
pub enum Step {
    Property(String),
    Index(Value),
    Push,
}

/// `->name` of [`Php::write`].
pub fn property_step(name: &str) -> Step {
    Step::Property(name.to_owned())
}

/// `[$key]` of [`Php::write`].
pub fn at(key: impl ToValue) -> Step {
    Step::Index(key.to_value())
}

/// What PHP code does with a value.
pub trait Php {
    /// `$this->$name(...$arguments)`.
    fn call(&self, name: &str, arguments: &[Value]) -> R;
    /// `$this?->$name(...$arguments)`.
    fn call_nullsafe(&self, name: &str, arguments: &[Value]) -> R;
    /// `$this(...$arguments)`.
    fn invoke(&self, arguments: &[Value]) -> R;
    /// `$this->$name`.
    fn get(&self, name: &str) -> R;
    /// `$this->$name = $value`.
    fn set(&self, name: &str, value: impl ToValue) -> R<()>;
    /// `$this[$key]`.
    fn at(&self, key: impl ToValue) -> R;
    /// `$this->a['b'][] = $value`, for the steps into the value.
    fn write(&mut self, steps: &[Step], value: impl ToValue) -> R<()>;
    /// `unset($this->a['b'])`, for the steps into the value.
    fn unset(&mut self, steps: &[Step]) -> R<()>;
    /// `$this instanceof $class`.
    fn is(&self, class: &str) -> bool;
    /// The pairs that `foreach` gives.
    fn each(&self) -> R<Vec<(Value, Value)>>;
    /// `count($this)`.
    fn count(&self) -> R<i64>;
    /// `$this::class`.
    fn class(&self) -> String;
    /// The object, for a value that is one.
    fn object(&self) -> &Object;
}

impl Php for Value {
    fn call(&self, name: &str, arguments: &[Value]) -> R {
        let Self::Object(object) = self else {
            return error(format!(
                "Call to a member function {name}() on {}",
                self.debug_type()
            ));
        };
        if let Some(answer) = natives::call(self, name, arguments) {
            return answer;
        }
        if let Some(answer) = object.call_method(name, arguments) {
            return answer;
        }
        if let Some(answer) = object.call_method(
            "__call",
            args![name, PhpArray::list(arguments.iter().cloned())],
        ) {
            return answer;
        }
        error(format!(
            "Call to undefined method {}::{name}()",
            object.class()
        ))
    }

    fn call_nullsafe(&self, name: &str, arguments: &[Value]) -> R {
        if self.is_null() {
            return Ok(Self::Null);
        }
        self.call(name, arguments)
    }

    fn invoke(&self, arguments: &[Value]) -> R {
        match self {
            Self::Array(callable) => callable
                .get(&Key::Int(0))
                .unwrap()
                .call(&text(callable.get(&Key::Int(1)).unwrap()), arguments),
            _ => self.call("__invoke", arguments),
        }
    }

    fn get(&self, name: &str) -> R {
        let Self::Object(object) = self else {
            return Ok(Self::Null);
        };
        if let Some(answer) = natives::get(self, name) {
            return answer;
        }
        if let Some(value) = php_reflection::read_property(&**object, name) {
            return value;
        }
        if let Some(value) = object.try_property(name.as_bytes())? {
            return Ok(value);
        }
        if let Some(value) = object.properties().get(&Key::from(name)) {
            return Ok(value.clone());
        }
        object
            .call_method("__get", args![name])
            .unwrap_or(Ok(Self::Null))
    }

    fn set(&self, name: &str, value: impl ToValue) -> R<()> {
        let object = self.object();
        let value = value.to_value();
        if let Some(answer) = natives::set(self, name, &value) {
            return answer;
        }
        classes::write_property(object, name, value)
    }

    fn at(&self, key: impl ToValue) -> R {
        let key = key.to_value();
        Ok(match self {
            Self::Array(array) => array.get(&self::key(&key)).cloned().unwrap_or_default(),
            Self::Object(object) => match object.offset_get(&key) {
                Some(value) => value?,
                None => self.call("offsetGet", &[key])?,
            },
            Self::String(string) => {
                let index = usize::try_from(ops::to_int(&key)).unwrap();
                string
                    .as_bytes()
                    .get(index..=index)
                    .unwrap_or_default()
                    .to_vec()
                    .to_value()
            }
            _ => Self::Null,
        })
    }

    fn write(&mut self, steps: &[Step], value: impl ToValue) -> R<()> {
        write_steps(self, steps, value.to_value())
    }

    fn unset(&mut self, steps: &[Step]) -> R<()> {
        let [step, rest @ ..] = steps else {
            return Ok(());
        };
        if !rest.is_empty() {
            let mut inner = read_step(self, step)?;
            inner.unset(rest)?;
            if matches!(inner, Self::Array(_)) {
                write_steps(self, std::slice::from_ref(step), inner)?;
            }
            return Ok(());
        }
        match (step, self) {
            (Step::Property(name), Self::Object(object)) => {
                classes::unset_property(object, name)?;
            }
            (Step::Index(key), Self::Array(array)) => {
                array.remove(&self::key(key));
            }
            (Step::Index(key), object @ Self::Object(_)) => {
                match object.object().offset_unset(key) {
                    Some(answer) => answer?,
                    None => {
                        object.call("offsetUnset", args![key])?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn is(&self, class: &str) -> bool {
        let Self::Object(object) = self else {
            return false;
        };
        let class = class.trim_start_matches('\\');
        object.class().eq_ignore_ascii_case(class)
            || object.instance_of(class)
            || php_reflection::is_a(object.class(), class)
            || natives::is(object, class)
    }

    fn each(&self) -> R<Vec<(Value, Value)>> {
        let object = match self {
            Self::Array(array) => {
                return Ok(array
                    .iter()
                    .map(|(key, value)| (Self::from(key.clone()), value.clone()))
                    .collect());
            }
            Self::Object(object) => object,
            other => panic!("foreach over {other:?}"),
        };
        if let Some(pairs) = object.traverse() {
            return pairs;
        }
        if let Some(pairs) = foreach(&**object, Keys::With) {
            return pairs?.collect();
        }
        if self.is("IteratorAggregate") {
            return self.call("getIterator", &[])?.each();
        }
        if self.is("Iterator") {
            let mut pairs = Vec::new();
            self.call("rewind", &[])?;
            while self.call("valid", &[])?.is_truthy() {
                let value = self.call("current", &[])?;
                pairs.push((self.call("key", &[])?, value));
                self.call("next", &[])?;
            }
            return Ok(pairs);
        }
        self::to_array(self).to_value().each()
    }

    fn count(&self) -> R<i64> {
        match self {
            Self::Array(array) => Ok(i64::try_from(array.len()).unwrap()),
            Self::Object(object) => match object.php_count() {
                Some(count) => count,
                None => self.call("count", &[]).map(|count| ops::to_int(&count)),
            },
            other => panic!("count() of {other:?}"),
        }
    }

    fn class(&self) -> String {
        self.object().class().to_owned()
    }

    #[track_caller]
    fn object(&self) -> &Object {
        match self {
            Self::Object(object) => object,
            other => panic!("{other:?} is not an object"),
        }
    }
}

fn read_step(base: &Value, step: &Step) -> R {
    match step {
        Step::Property(name) => base.get(name),
        Step::Index(key) => base.at(key),
        Step::Push => Ok(Value::Null),
    }
}

fn write_steps(base: &mut Value, steps: &[Step], value: Value) -> R<()> {
    let [step, rest @ ..] = steps else {
        *base = value;
        return Ok(());
    };
    let value = if rest.is_empty() {
        value
    } else {
        // `$a['b']['c'] = $v`: the inner value is changed, then put back
        // unless it is an object.
        let mut inner = read_step(base, step)?;
        let is_object = matches!(inner, Value::Object(_));
        write_steps(&mut inner, rest, value)?;
        if is_object {
            return Ok(());
        }
        inner
    };
    if base.is_null() {
        *base = Value::Array(PhpArray::new());
    }
    match (step, base) {
        (Step::Property(name), object) => object.set(name, value),
        (Step::Index(key), Value::Array(array)) => {
            array.insert(self::key(key), value);
            Ok(())
        }
        (Step::Push, Value::Array(array)) => {
            array.push(value).unwrap();
            Ok(())
        }
        (step, Value::Object(object)) => {
            let offset = match step {
                Step::Index(key) => Some(key),
                _ => None,
            };
            match object.offset_set(offset, value.clone()) {
                Some(answer) => answer,
                None => object
                    .to_value()
                    .call("offsetSet", args![offset, value])
                    .map(|_| ()),
            }
        }
        (_, other) => panic!("cannot write into {other:?}"),
    }
}

/// The pairs of a `foreach` that can stop before the end: an iterator reads
/// no element after the one where the loop stops.
pub fn steps(list: &Value) -> R<Box<dyn Iterator<Item = R<(Value, Value)>>>> {
    if !list.is("Iterator") {
        return Ok(Box::new(list.each()?.into_iter().map(Ok)));
    }
    list.call("rewind", &[])?;
    let list = list.clone();
    let mut first = true;
    Ok(Box::new(std::iter::from_fn(move || {
        let mut step = || {
            if !std::mem::take(&mut first) {
                list.call("next", &[])?;
            }
            if !list.call("valid", &[])?.is_truthy() {
                return Ok(None);
            }
            let value = list.call("current", &[])?;
            Ok(Some((list.call("key", &[])?, value)))
        };
        step().transpose()
    })))
}

/// A `\Closure`.
pub fn closure(body: impl Fn(&[Value]) -> R + Send + Sync + 'static) -> Value {
    Closure::throwing_object(body)
}

/// The argument of a function, or `null`.
pub fn param(arguments: &[Value], index: usize) -> Value {
    arguments.get(index).cloned().unwrap_or_default()
}

/// The argument of a function, or its default value.
pub fn param_or(arguments: &[Value], index: usize, default: impl ToValue) -> Value {
    arguments
        .get(index)
        .cloned()
        .unwrap_or_else(|| default.to_value())
}

/// `...$name`: the arguments from an index on.
pub fn rest(arguments: &[Value], from: usize) -> Value {
    Value::Array(PhpArray::list(
        arguments.iter().skip(from).cloned().collect::<Vec<_>>(),
    ))
}

/// `(object) $value`.
pub fn cast_object(value: impl ToValue) -> Value {
    match value.to_value() {
        object @ Value::Object(_) => object,
        other => StdClass::object(self::to_array(&other)),
    }
}

/// `(array) $value`.
pub fn cast_array(value: impl ToValue) -> Value {
    Value::Array(self::to_array(&value.to_value()))
}

/// `isset(...)`: the value is there and is not `null`.
pub fn isset(value: impl FnOnce() -> R) -> bool {
    value().is_ok_and(|value| !value.is_null())
}

/// `$value ?? $default`, for the value of an expression that can be absent.
pub fn coalesce(value: impl FnOnce() -> R) -> Option<Value> {
    value().ok().filter(|value| !value.is_null())
}

/// `$a . $b . $c`.
pub fn concat(parts: &[Value]) -> Value {
    Value::from(parts.iter().map(text).collect::<String>())
}

/// `$a == $b`.
pub fn equal(a: impl ToValue, b: impl ToValue) -> bool {
    php2rs_compatibility_tools::value::compare::loose_equals(&a.to_value(), &b.to_value())
}

/// `$a === $b`.
pub fn identical(a: impl ToValue, b: impl ToValue) -> bool {
    assertions::is_identical(&a.to_value(), &b.to_value())
}

/// A variable that closures share by reference (`use (&$name)`).
#[derive(Debug, Clone, Default)]
pub struct Reference(std::sync::Arc<std::sync::Mutex<Value>>);

impl Reference {
    pub fn new(value: impl ToValue) -> Self {
        Self(std::sync::Arc::new(std::sync::Mutex::new(value.to_value())))
    }

    pub fn value(&self) -> Value {
        self.0.lock().unwrap().clone()
    }

    pub fn assign(&self, value: impl ToValue) {
        *self.0.lock().unwrap() = value.to_value();
    }

    pub fn write(&self, steps: &[Step], value: impl ToValue) -> R<()> {
        self.0.lock().unwrap().write(steps, value)
    }
}

/// The values that a generator yields.
#[derive(Debug, Default)]
pub struct Yielded {
    pairs: Vec<(Value, Value)>,
    next: i64,
}

impl Yielded {
    pub fn new() -> Self {
        Self::default()
    }

    /// `yield $value`.
    pub fn value(&mut self, value: impl ToValue) {
        self.pairs.push((Value::Int(self.next), value.to_value()));
        self.next += 1;
    }

    /// `yield $key => $value`.
    pub fn pair(&mut self, key: impl ToValue, value: impl ToValue) {
        self.pairs.push((key.to_value(), value.to_value()));
    }

    /// `yield from $values`.
    pub fn from(&mut self, values: impl ToValue) -> R<()> {
        self.pairs.extend(values.to_value().each()?);
        Ok(())
    }

    /// `throw $exception`, after the elements.
    pub fn fail(self, exception: impl ToValue) -> Value {
        let thrown = throw::<()>(exception).unwrap_err();
        library::Iter::generator(self.pairs, Some(thrown))
    }

    pub fn finish(self) -> Value {
        library::Iter::generator(self.pairs, None)
    }
}

/// `...$value` in the arguments of a call.
pub fn spread(value: &Value) -> R<Vec<Value>> {
    Ok(value.each()?.into_iter().map(|(_, value)| value).collect())
}

//! PHPUnit's assertions, on PHP values.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::datetime::{DateTime, DateTimeImmutable};
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, ops};

use super::{Php, R, ToValue, objects, param, text};

/// `$a === $b`. Two wrappers of one Rust object are the same PHP object.
pub fn is_identical(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            std::ptr::addr_eq(std::sync::Arc::as_ptr(a), std::sync::Arc::as_ptr(b))
                || a.identical_enum(b)
                || objects::address(a).is_some_and(|address| objects::address(b) == Some(address))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len()
                && a.iter()
                    .zip(b.iter())
                    .all(|((k, v), (l, w))| k == l && is_identical(v, w))
        }
        _ => a.identical(b),
    }
}

trait IdenticalEnum {
    fn identical_enum(&self, other: &Self) -> bool;
}

impl IdenticalEnum for Object {
    fn identical_enum(&self, other: &Self) -> bool {
        self.instance_of("UnitEnum")
            && self.class() == other.class()
            && self.properties() == other.properties()
    }
}

fn date(value: &Object) -> Option<DateTimeImmutable> {
    value
        .downcast_ref::<DateTime>()
        .map(DateTime::get)
        .or_else(|| value.downcast_ref::<DateTimeImmutable>().cloned())
}

/// PHPUnit's `assertEquals()`: arrays by key, objects by class and
/// properties, dates by instant, scalars with `==`.
fn is_equal(a: &Value, b: &Value, delta: f64, depth: usize) -> bool {
    match (a, b) {
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len()
                && a.iter().all(|(key, value)| {
                    b.get(key)
                        .is_some_and(|other| is_equal(value, other, delta, depth))
                })
        }
        (Value::Object(x), Value::Object(y)) => {
            if is_identical(a, b) {
                return true;
            }
            if let (Some(x), Some(y)) = (date(x), date(y)) {
                let seconds = |date: &DateTimeImmutable| {
                    date.timestamp() as f64 + f64::from(date.microsecond()) / 1e6
                };
                return (seconds(&x) - seconds(&y)).abs() <= delta;
            }
            if x.class() != y.class() {
                return false;
            }
            if let Some(order) = x.compare_to(&**y) {
                return order.is_eq();
            }
            // A cycle: PHPUnit does not go into it again.
            depth > 12
                || is_equal(
                    &Value::Array(objects::properties(x)),
                    &Value::Array(objects::properties(y)),
                    delta,
                    depth + 1,
                )
        }
        (Value::Object(object), Value::String(string))
        | (Value::String(string), Value::Object(object)) => object
            .to_php_string()
            .is_some_and(|object| object == *string),
        (Value::Object(_) | Value::Array(_), _) | (_, Value::Object(_) | Value::Array(_)) => false,
        (Value::Null | Value::Bool(_), _) | (_, Value::Null | Value::Bool(_)) => {
            a.is_truthy() == b.is_truthy()
        }
        // A number and a numeric string are compared as numbers.
        (Value::String(_), Value::String(_)) => text(a) == text(b),
        (Value::String(string), _) | (_, Value::String(string))
            if !php2rs_compatibility_tools::value::numeric::is_numeric(string.as_bytes()) =>
        {
            text(a) == text(b)
        }
        _ => (ops::to_float(a) - ops::to_float(b)).abs() <= delta,
    }
}

/// `assertEquals()` as a condition.
pub fn equals(a: &Value, b: &Value) -> bool {
    is_equal(a, b, 0.0, 0)
}

/// A value for a failure message.
pub fn show(value: &Value) -> String {
    let text = match value {
        Value::Object(object) => format!(
            "{} {:?}",
            object.class(),
            objects::properties(object).iter().collect::<Vec<_>>()
        ),
        other => format!("{other:?}"),
    };
    text.chars().take(4000).collect()
}

#[track_caller]
pub fn assert_same(expected: impl ToValue, actual: impl ToValue) {
    let (expected, actual) = (expected.to_value(), actual.to_value());
    assert!(
        is_identical(&expected, &actual),
        "assertSame\nexpected {}\n  actual {}",
        show(&expected),
        show(&actual)
    );
}

#[track_caller]
pub fn assert_not_same(expected: impl ToValue, actual: impl ToValue) {
    let (expected, actual) = (expected.to_value(), actual.to_value());
    assert!(
        !is_identical(&expected, &actual),
        "assertNotSame {}",
        show(&actual)
    );
}

#[track_caller]
pub fn assert_equals(expected: impl ToValue, actual: impl ToValue) {
    assert_equals_with_delta(expected, actual, 0.0);
}

#[track_caller]
pub fn assert_equals_with_delta(expected: impl ToValue, actual: impl ToValue, delta: impl ToValue) {
    let delta = ops::to_float(&delta.to_value());
    let (expected, actual) = (expected.to_value(), actual.to_value());
    assert!(
        is_equal(&expected, &actual, delta, 0),
        "assertEquals\nexpected {}\n  actual {}",
        show(&expected),
        show(&actual)
    );
}

#[track_caller]
pub fn assert_not_equals(expected: impl ToValue, actual: impl ToValue) {
    let (expected, actual) = (expected.to_value(), actual.to_value());
    assert!(
        !equals(&expected, &actual),
        "assertNotEquals {}",
        show(&actual)
    );
}

#[track_caller]
pub fn assert_true(actual: impl ToValue) {
    let actual = actual.to_value();
    assert_eq!(actual, Value::Bool(true), "assertTrue");
}

#[track_caller]
pub fn assert_false(actual: impl ToValue) {
    let actual = actual.to_value();
    assert_eq!(actual, Value::Bool(false), "assertFalse");
}

#[track_caller]
pub fn assert_not_false(actual: impl ToValue) {
    assert_ne!(actual.to_value(), Value::Bool(false), "assertNotFalse");
}

#[track_caller]
pub fn assert_null(actual: impl ToValue) {
    let actual = actual.to_value();
    assert!(actual.is_null(), "assertNull {}", show(&actual));
}

#[track_caller]
pub fn assert_not_null(actual: impl ToValue) {
    assert!(!actual.to_value().is_null(), "assertNotNull");
}

/// `empty($value)`; an empty `Countable` is empty for PHPUnit.
fn is_empty(value: &Value) -> bool {
    match value {
        Value::Object(object) if object.php_count().is_some() => {
            value.count().is_ok_and(|count| count == 0)
        }
        _ => !value.is_truthy(),
    }
}

#[track_caller]
pub fn assert_empty(actual: impl ToValue) {
    let actual = actual.to_value();
    if actual.is("Traversable") {
        let elements = actual.each().unwrap();
        assert!(
            elements.is_empty(),
            "assertEmpty: {} elements",
            elements.len()
        );
        return;
    }
    assert!(is_empty(&actual), "assertEmpty {}", show(&actual));
}

#[track_caller]
pub fn assert_not_empty(actual: impl ToValue) {
    let actual = actual.to_value();
    assert!(!is_empty(&actual), "assertNotEmpty {}", show(&actual));
}

/// `count()` as PHPUnit does it: a `Countable`, else the elements of an
/// iterator.
fn count(value: &Value) -> R<i64> {
    match value {
        Value::Object(object)
            if object.php_count().is_none() && object.call_method("count", &[]).is_none() =>
        {
            if !value.is("Iterator") {
                return Ok(i64::try_from(value.each()?.len()).unwrap());
            }
            // The iterator goes back to where it was.
            let key = value.call("key", &[])?;
            let count = value.each()?.len();
            if !key.is_null() {
                value.call("rewind", &[])?;
                while value.call("valid", &[])?.is_truthy()
                    && !super::identical(&key, value.call("key", &[])?)
                {
                    value.call("next", &[])?;
                }
            }
            Ok(i64::try_from(count).unwrap())
        }
        _ => value.count(),
    }
}

#[track_caller]
pub fn assert_count(expected: impl ToValue, actual: impl ToValue) {
    let actual = actual.to_value();
    let count = count(&actual).unwrap();
    assert_eq!(
        ops::to_int(&expected.to_value()),
        count,
        "assertCount {}",
        show(&actual)
    );
}

#[track_caller]
pub fn assert_instance_of(class: &str, actual: impl ToValue) {
    let actual = actual.to_value();
    assert!(
        actual.is(class),
        "assertInstanceOf {class}: {}",
        show(&actual)
    );
}

#[track_caller]
pub fn assert_not_instance_of(class: &str, actual: impl ToValue) {
    let actual = actual.to_value();
    assert!(
        !actual.is(class),
        "assertNotInstanceOf {class}: {}",
        show(&actual)
    );
}

#[track_caller]
pub fn assert_contains_only_instances_of(class: &str, actual: impl ToValue) {
    for (_, value) in actual.to_value().each().unwrap() {
        assert_instance_of(class, value);
    }
}

fn has_key(array: &Value, key: &Value) -> bool {
    match array {
        Value::Array(array) => array.contains_key(&super::key(key)),
        Value::Object(object) => object
            .offset_exists(key)
            .unwrap_or_else(|| {
                array
                    .call("offsetExists", std::slice::from_ref(key))
                    .map(|exists| exists.is_truthy())
            })
            .unwrap(),
        _ => false,
    }
}

#[track_caller]
pub fn assert_array_has_key(key: impl ToValue, array: impl ToValue) {
    let (key, array) = (key.to_value(), array.to_value());
    assert!(
        has_key(&array, &key),
        "assertArrayHasKey {key:?}: {}",
        show(&array)
    );
}

#[track_caller]
pub fn assert_array_not_has_key(key: impl ToValue, array: impl ToValue) {
    let (key, array) = (key.to_value(), array.to_value());
    assert!(
        !has_key(&array, &key),
        "assertArrayNotHasKey {key:?}: {}",
        show(&array)
    );
}

fn contains(needle: &Value, haystack: &Value) -> bool {
    haystack
        .each()
        .unwrap()
        .iter()
        .any(|(_, value)| is_identical(needle, value))
}

#[track_caller]
pub fn assert_contains(needle: impl ToValue, haystack: impl ToValue) {
    let (needle, haystack) = (needle.to_value(), haystack.to_value());
    assert!(
        contains(&needle, &haystack),
        "assertContains {}: {}",
        show(&needle),
        show(&haystack)
    );
}

#[track_caller]
pub fn assert_not_contains(needle: impl ToValue, haystack: impl ToValue) {
    let (needle, haystack) = (needle.to_value(), haystack.to_value());
    assert!(
        !contains(&needle, &haystack),
        "assertNotContains {}",
        show(&needle)
    );
}

#[track_caller]
pub fn assert_string_contains_string(needle: impl ToValue, haystack: impl ToValue) {
    let (needle, haystack) = (text(&needle.to_value()), text(&haystack.to_value()));
    assert!(haystack.contains(&needle), "{needle:?} in {haystack:?}");
}

#[track_caller]
pub fn assert_string_contains_string_ignoring_case(needle: impl ToValue, haystack: impl ToValue) {
    assert_string_contains_string(
        text(&needle.to_value()).to_lowercase(),
        text(&haystack.to_value()).to_lowercase(),
    );
}

#[track_caller]
pub fn assert_string_not_contains_string(needle: impl ToValue, haystack: impl ToValue) {
    let (needle, haystack) = (text(&needle.to_value()), text(&haystack.to_value()));
    assert!(
        !haystack.contains(&needle),
        "{needle:?} not in {haystack:?}"
    );
}

#[track_caller]
pub fn assert_object_has_property(name: &str, actual: impl ToValue) {
    let actual = actual.to_value();
    assert!(
        objects::properties(actual.object()).contains_key(&name.into()),
        "assertObjectHasProperty {name}"
    );
}

macro_rules! assert_type {
    ($($name:ident: $pattern:pat => _;)*) => {
        $(#[track_caller]
        pub fn $name(actual: impl ToValue) {
            let actual = actual.to_value();
            assert!(matches!(actual, $pattern), "{}: {}", stringify!($name), show(&actual));
        })*
    };
}

assert_type! {
    assert_is_array: Value::Array(_) => _;
    assert_is_int: Value::Int(_) => _;
    assert_is_float: Value::Float(_) => _;
    assert_is_string: Value::String(_) => _;
    assert_is_resource: Value::Resource(_) => _;
}

macro_rules! assert_order {
    ($($name:ident $test:ident;)*) => {
        $(#[track_caller]
        pub fn $name(expected: impl ToValue, actual: impl ToValue) {
            let (expected, actual) = (expected.to_value(), actual.to_value());
            assert!(
                ops::compare(&actual, &expected).$test(),
                "{}\nexpected {}\n  actual {}",
                stringify!($name),
                show(&expected),
                show(&actual)
            );
        })*
    };
}

assert_order! {
    assert_greater_than is_gt;
    assert_greater_than_or_equal is_ge;
    assert_less_than is_lt;
    assert_less_than_or_equal is_le;
}

/// `assertArraySubset()`: the actual array with the subset written over it
/// is equal to the actual array.
#[track_caller]
pub fn assert_array_subset(subset: impl ToValue, actual: impl ToValue, strict: bool) {
    fn covers(subset: &Value, actual: &Value, strict: bool) -> bool {
        match (subset, actual) {
            (Value::Array(subset), Value::Array(actual)) => subset.iter().all(|(key, value)| {
                actual
                    .get(key)
                    .is_some_and(|other| covers(value, other, strict))
            }),
            _ if strict => is_identical(subset, actual),
            _ => equals(subset, actual),
        }
    }
    let (subset, actual) = (subset.to_value(), actual.to_value());
    assert!(
        covers(&subset, &actual, strict),
        "assertArraySubset\nexpected {}\n  actual {}",
        show(&subset),
        show(&actual)
    );
}

/// `fail($message)`.
#[track_caller]
pub fn fail(message: impl ToValue) -> ! {
    panic!("{}", text(&message.to_value()));
}

/// A constraint of PHPUnit, such as `$this->isInstanceOf($class)`.
#[derive(Debug)]
struct Constraint {
    kind: &'static str,
    arguments: Vec<Value>,
}

impl php2rs_compatibility_tools::value::PhpObject for Constraint {
    fn class(&self) -> &'static str {
        "PHPUnit\\Framework\\Constraint\\Constraint"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    /// `evaluate($other, $description, true)`.
    fn call_method(&self, name: &str, a: &[Value]) -> Option<R> {
        (name == "evaluate").then(|| Ok(Value::Bool(satisfies(self, &a[0]))))
    }
}

/// `new $class(...$arguments)` of `PHPUnit\Framework\Constraint`.
pub fn new_constraint(class: &str, arguments: &[Value]) -> Option<R> {
    let kind = match class.strip_prefix("PHPUnit\\Framework\\Constraint\\")? {
        "ArrayHasKey" => "arrayHasKey",
        "Callback" => "callback",
        "IsEqual" => "equalTo",
        _ => return None,
    };
    Some(Ok(constraint(kind, arguments)))
}

pub fn constraint(kind: &'static str, arguments: &[Value]) -> Value {
    Value::new_object(Constraint {
        kind,
        arguments: arguments.to_vec(),
    })
}

fn satisfies(constraint: &Constraint, actual: &Value) -> bool {
    let argument = || param(&constraint.arguments, 0);
    match constraint.kind {
        "anything" => true,
        "isInstanceOf" => actual.is(&text(&argument())),
        "identicalTo" => is_identical(&argument(), actual),
        "equalTo" => equals(&argument(), actual),
        "isNull" => actual.is_null(),
        "callback" => argument()
            .invoke(std::slice::from_ref(actual))
            .unwrap()
            .is_truthy(),
        "arrayHasKey" => !actual.at(argument()).unwrap().is_null(),
        "isType" => actual.gettype() == text(&argument()),
        "logicalAnd" => constraint
            .arguments
            .iter()
            .all(|part| matches(part, actual)),
        "logicalOr" => constraint
            .arguments
            .iter()
            .any(|part| matches(part, actual)),
        "logicalNot" => !matches(&argument(), actual),
        "containsEqual" => actual
            .each()
            .unwrap()
            .iter()
            .any(|(_, value)| equals(&argument(), value)),
        "stringStartsWith" => text(actual).starts_with(&text(&argument())),
        "stringContains" => text(actual).contains(&text(&argument())),
        "greaterThan" => ops::compare(actual, &argument()).is_gt(),
        kind => panic!("the constraint {kind}"),
    }
}

/// Is the value as expected: equal, or as a constraint says?
pub fn matches(expected: &Value, actual: &Value) -> bool {
    if let Value::Object(object) = expected
        && let Some(constraint) = object.downcast_ref::<Constraint>()
    {
        return satisfies(constraint, actual);
    }
    equals(expected, actual)
}

/// An argument of a call of a mock.
#[track_caller]
pub fn assert_argument(expected: &Value, actual: Option<&Value>) {
    let actual = actual.cloned().unwrap_or_default();
    assert!(
        matches(expected, &actual),
        "expected the argument {}, got {}",
        show(expected),
        show(&actual)
    );
}

/// `assertThat($value, $constraint)`.
#[track_caller]
pub fn assert_that(actual: impl ToValue, constraint: impl ToValue) {
    assert_argument(&constraint.to_value(), Some(&actual.to_value()));
}

/// `assertJsonStringEqualsJsonString($expected, $actual)`.
#[track_caller]
pub fn assert_json_string_equals_json_string(expected: impl ToValue, actual: impl ToValue) {
    let decode = |json: &Value| {
        let json = text(json);
        php2rs_compatibility_tools::value::json::decode_object(json.as_bytes(), 512, false)
            .unwrap_or_else(|_| panic!("{json} is not JSON"))
    };
    assert_equals(decode(&expected.to_value()), decode(&actual.to_value()));
}

/// `assertMatchesRegularExpression($pattern, $string)`.
#[track_caller]
pub fn assert_matches_regular_expression(pattern: impl ToValue, string: impl ToValue) {
    let (pattern, string) = (text(&pattern.to_value()), text(&string.to_value()));
    assert!(
        super::matches_pattern(&pattern, &string),
        "{string:?} does not match {pattern}"
    );
}

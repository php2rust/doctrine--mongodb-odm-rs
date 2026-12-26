//! Exceptions: the tests that expect one, and `catch`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_doctrine_persistence::php_reflection;

use super::{R, ToValue, objects, text};

/// An exception as a PHP object.
#[derive(Debug)]
pub struct Exception(pub Thrown);

impl PhpObject for Exception {
    fn class(&self) -> &str {
        &self.0.class
    }

    fn properties(&self) -> PhpArray {
        let mut properties = self.0.properties.clone();
        properties.insert("message", Value::String(self.0.message.clone()));
        properties.insert("code", Value::Int(self.0.code));
        properties
    }

    fn instance_of(&self, class: &str) -> bool {
        thrown_is(&self.0, class)
    }

    fn call_method(&self, name: &str, _: &[Value]) -> Option<R> {
        Some(Ok(match name {
            "getMessage" => Value::String(self.0.message.clone()),
            "getCode" => Value::Int(self.0.code),
            "getPrevious" => self
                .0
                .previous
                .as_ref()
                .map_or(Value::Null, |previous| exception(&previous.as_ref().clone())),
            _ => {
                let property = name.strip_prefix("get")?;
                let mut letters = property.chars();
                let property =
                    letters.next()?.to_ascii_lowercase().to_string() + letters.as_str();
                self.0.property(&property)?.clone()
            }
        }))
    }
}

/// The exception object of what was thrown.
pub fn exception(thrown: &Thrown) -> Value {
    match &thrown.object {
        Some(object) => Value::Object(object.clone()),
        None => Value::new_object(Exception(thrown.clone())),
    }
}

/// `throw $value`.
pub fn throw<T>(value: impl ToValue) -> R<T> {
    let value = value.to_value();
    let Value::Object(object) = value else {
        panic!("throw {value:?}");
    };
    Err(match object.downcast_ref::<Exception>() {
        Some(exception) => exception.0.clone(),
        None => Thrown::from_object(object),
    })
}

/// `$thrown instanceof $class`.
pub fn thrown_is(thrown: &Thrown, class: &str) -> bool {
    let class = class.trim_start_matches('\\');
    thrown.class.eq_ignore_ascii_case(class)
        || matches!(class, "Throwable" | "Stringable")
        || (class == "Exception" && !thrown.class.ends_with("Error"))
        || (class == "Error" && thrown.class.ends_with("Error"))
        || php_reflection::thrown_is_a(thrown, class)
        || thrown
            .object
            .as_ref()
            .is_some_and(|object| object.instance_of(class))
        || objects::exception_parents(&thrown.class).contains(&class)
}

/// What a test expects to be thrown.
#[derive(Debug, Default)]
pub struct Expected {
    class: Option<String>,
    message: Option<String>,
    pattern: Option<String>,
    code: Option<i64>,
}

/// `$this->expectException($class)`.
pub fn expect_exception(class: impl ToValue) -> Expected {
    Expected {
        class: Some(text(&class.to_value())),
        ..Expected::default()
    }
}

/// `$this->expectExceptionObject($exception)`.
pub fn expect_exception_object(exception: impl ToValue) -> Expected {
    let exception = exception.to_value();
    let thrown = throw::<()>(exception).unwrap_err();
    Expected {
        class: Some(thrown.class.clone()),
        message: Some(thrown.message.to_string_lossy().into_owned()),
        ..Expected::default()
    }
}

/// `$this->expectExceptionMessage($message)` without a class.
pub fn expect_exception_message(message: impl ToValue) -> Expected {
    Expected::default().message(message)
}

impl Expected {
    /// `$this->expectExceptionMessage($message)`: a part of the message.
    #[must_use]
    pub fn message(mut self, message: impl ToValue) -> Self {
        self.message = Some(text(&message.to_value()));
        self
    }

    /// `$this->expectExceptionMessageMatches($pattern)`.
    #[must_use]
    pub fn message_matches(mut self, pattern: impl ToValue) -> Self {
        self.pattern = Some(text(&pattern.to_value()));
        self
    }

    /// `$this->expectExceptionCode($code)`.
    #[must_use]
    pub const fn code(mut self, code: i64) -> Self {
        self.code = Some(code);
        self
    }

    /// The rest of the test: it must throw this.
    #[track_caller]
    pub fn thrown_by(self, body: impl FnOnce() -> R<()>) -> R<()> {
        let Err(thrown) = body() else {
            panic!("nothing was thrown, expected {self:?}");
        };
        if let Some(class) = &self.class {
            assert!(thrown_is(&thrown, class), "expected {class}, got {thrown}");
        }
        let message = thrown.message.to_string_lossy();
        if let Some(expected) = &self.message {
            assert!(
                message.contains(expected.as_str()),
                "expected the message {expected:?}, got {thrown}"
            );
        }
        if let Some(pattern) = &self.pattern {
            assert!(
                super::functions::matches_pattern(pattern, &message),
                "expected a message like {pattern}, got {thrown}"
            );
        }
        if let Some(code) = self.code {
            assert_eq!(code, thrown.code);
        }
        Ok(())
    }
}

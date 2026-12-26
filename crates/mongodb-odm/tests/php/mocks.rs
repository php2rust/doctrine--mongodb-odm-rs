//! PHPUnit's mock objects, for the interfaces that PHP code calls by name.
//!
//! Upstream: none

use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::PhpObject;

use super::{Php, PhpArray, R, ToValue, Value, args, assertions, closure, error, ops, text};

/// How often a method can be called.
#[derive(Debug, Clone, Copy)]
enum Times {
    Any,
    Exactly(usize),
    AtLeast(usize),
}

#[derive(Debug, Clone, Default)]
enum Answer {
    #[default]
    Null,
    Itself,
    Value(Value),
    InOrder(Vec<Value>),
    Callback(Value),
    Throw(Value),
}

#[derive(Debug)]
struct Rule {
    times: Times,
    method: String,
    with: Option<Vec<Value>>,
    answer: Answer,
    calls: usize,
}

#[derive(Debug, Clone)]
struct Mock {
    class: String,
    rules: Arc<Mutex<Vec<Arc<Mutex<Rule>>>>>,
}

/// `$this->expects(...)`: the rule that the test goes on to describe.
#[derive(Debug, Clone)]
struct Invocation(Arc<Mutex<Rule>>);

/// `$this->once()` and so on.
#[derive(Debug, Clone, Copy)]
struct Matcher(Times);

/// `$this->createMock($class)`, and `createStub()`.
pub fn create_mock(class: impl ToValue) -> Value {
    Value::new_object(Mock {
        class: text(&class.to_value()),
        rules: Arc::default(),
    })
}

/// Whether the object is a mock.
pub fn is_mock(object: &super::Object) -> bool {
    object.downcast_ref::<Mock>().is_some()
}

fn matcher(times: Times) -> Value {
    Value::new_object(Matcher(times))
}

pub fn any() -> Value {
    matcher(Times::Any)
}

pub fn once() -> Value {
    matcher(Times::Exactly(1))
}

pub fn never() -> Value {
    matcher(Times::Exactly(0))
}

pub fn at_least_once() -> Value {
    matcher(Times::AtLeast(1))
}

pub fn exactly(times: impl ToValue) -> Value {
    let times = ops::to_int(&times.to_value());
    matcher(Times::Exactly(usize::try_from(times).unwrap()))
}

/// `$mock` of a class: every method answers `null` until a rule says more.
impl Mock {
    fn rule(&self, times: Times, method: &str) -> Value {
        let rule = Arc::new(Mutex::new(Rule {
            times,
            method: method.to_owned(),
            with: None,
            answer: Answer::Null,
            calls: 0,
        }));
        self.rules.lock().unwrap().push(rule.clone());
        Value::new_object(Invocation(rule))
    }
}

impl Drop for Mock {
    /// PHPUnit's verification at the end of the test.
    fn drop(&mut self) {
        if Arc::strong_count(&self.rules) > 1 || std::thread::panicking() {
            return;
        }
        for rule in self.rules.lock().unwrap().iter() {
            let rule = rule.lock().unwrap();
            let expected = match rule.times {
                Times::Any => true,
                Times::Exactly(times) => rule.calls == times,
                Times::AtLeast(times) => rule.calls >= times,
            };
            assert!(
                expected,
                "{}::{}() was called {} times, expected {:?}",
                self.class, rule.method, rule.calls, rule.times
            );
        }
    }
}

impl PhpObject for Mock {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn offset_get(&self, offset: &Value) -> Option<R> {
        self.call_method("offsetGet", args![offset])
    }

    fn offset_exists(&self, offset: &Value) -> Option<R<bool>> {
        let exists = self.call_method("offsetExists", args![offset])?;
        Some(exists.map(|exists| exists.is_truthy()))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<R<()>> {
        let offset = offset.cloned().unwrap_or_default();
        Some(self.call_method("offsetSet", &[offset, value])?.map(|_| ()))
    }

    fn offset_unset(&self, offset: &Value) -> Option<R<()>> {
        Some(self.call_method("offsetUnset", args![offset])?.map(|_| ()))
    }

    fn call_method(&self, name: &str, a: &[Value]) -> Option<R> {
        if name == "expects" {
            let times = a[0].object().downcast_ref::<Matcher>().unwrap().0;
            return Some(Ok(self.rule(times, "")));
        }
        if name == "method" {
            return Some(Ok(self.rule(Times::Any, &text(&a[0]))));
        }
        let rules = self.rules.lock().unwrap().clone();
        let rule = rules.iter().find(|rule| {
            let rule = rule.lock().unwrap();
            rule.method.eq_ignore_ascii_case(name)
                && match rule.times {
                    Times::Exactly(times) => rule.calls < times || rules.len() == 1,
                    _ => true,
                }
        });
        let Some(rule) = rule else {
            return Some(Ok(Value::Null));
        };
        let (answer, calls) = {
            let mut rule = rule.lock().unwrap();
            rule.calls += 1;
            for (index, expected) in rule.with.iter().flatten().enumerate() {
                assertions::assert_argument(expected, a.get(index));
            }
            (rule.answer.clone(), rule.calls)
        };
        Some(match answer {
            Answer::Null => Ok(Value::Null),
            Answer::Itself => Ok(Value::new_object(self.clone())),
            Answer::Value(value) => Ok(value),
            Answer::InOrder(values) => Ok(super::param(&values, calls - 1)),
            Answer::Callback(callback) => callback.invoke(a),
            Answer::Throw(exception) => super::throw(exception),
        })
    }
}

impl PhpObject for Matcher {
    fn class(&self) -> &'static str {
        "PHPUnit\\Framework\\MockObject\\Rule\\InvocationOrder"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

impl PhpObject for Invocation {
    fn class(&self) -> &'static str {
        "PHPUnit\\Framework\\MockObject\\Builder\\InvocationMocker"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, a: &[Value]) -> Option<R> {
        let mut rule = self.0.lock().unwrap();
        match name {
            "method" => rule.method = text(&a[0]),
            "with" => rule.with = Some(a.to_vec()),
            "willReturn" if a.len() > 1 => rule.answer = Answer::InOrder(a.to_vec()),
            "willReturn" => rule.answer = Answer::Value(a[0].clone()),
            "willReturnOnConsecutiveCalls" => rule.answer = Answer::InOrder(a.to_vec()),
            "willReturnCallback" => rule.answer = Answer::Callback(a[0].clone()),
            "willReturnSelf" => rule.answer = Answer::Itself,
            "willThrowException" => rule.answer = Answer::Throw(a[0].clone()),
            "willReturnMap" => {
                let map = a[0].clone();
                rule.answer = Answer::Callback(closure(move |a| {
                    for (_, row) in map.each()? {
                        let mut row: Vec<Value> =
                            row.each()?.into_iter().map(|(_, value)| value).collect();
                        let answer = row.pop().unwrap_or_default();
                        if row.len() == a.len()
                            && row.iter().zip(a).all(|(a, b)| super::identical(a, b))
                        {
                            return Ok(answer);
                        }
                    }
                    Ok(Value::Null)
                }));
            }
            _ => {
                return Some(error(format!(
                    "Call to undefined method {name}() of a mock"
                )));
            }
        }
        drop(rule);
        Some(Ok(Value::new_object(self.clone())))
    }
}

/// `new $class` of a constraint, for `args![...]` of `with()`.
pub fn callback(function: impl ToValue) -> Value {
    assertions::constraint("callback", args![function])
}

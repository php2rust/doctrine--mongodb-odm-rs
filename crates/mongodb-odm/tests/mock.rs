//! `createMock()`: an object that answers its methods with fixed values and
//! records the calls.
//!
//! Upstream: none

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};

/// A mock of a class or an interface.
#[derive(Debug)]
pub struct Mock {
    class: String,
    parents: Vec<String>,
    returns: HashMap<String, Value>,
    calls: Mutex<Vec<(String, Vec<Value>)>>,
}

impl Mock {
    /// `createMock($class)`, which is also an instance of these classes.
    pub fn new(class: &str, parents: &[&str]) -> Self {
        Self {
            class: class.to_owned(),
            parents: parents.iter().map(|&p| p.to_owned()).collect(),
            returns: HashMap::new(),
            calls: Mutex::default(),
        }
    }

    /// `method($name)->willReturn($value)`.
    pub fn returns(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.returns.insert(name.to_lowercase(), value.into());
        self
    }

    /// The object, and the handle that knows its calls.
    pub fn build(self) -> (Object, Arc<Self>) {
        let mock = Arc::new(self);
        (mock.clone(), mock)
    }

    /// The arguments of each call of a method.
    pub fn calls(&self, name: &str) -> Vec<Vec<Value>> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|(called, _)| called.eq_ignore_ascii_case(name))
            .map(|(_, arguments)| arguments.clone())
            .collect()
    }

    fn record(&self, name: &str, arguments: &[Value]) -> Value {
        self.calls
            .lock()
            .unwrap()
            .push((name.to_owned(), arguments.to_vec()));
        self.returns
            .get(&name.to_lowercase())
            .cloned()
            .unwrap_or_default()
    }
}

impl PhpObject for Mock {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        self.class.eq_ignore_ascii_case(class)
            || self.parents.iter().any(|p| p.eq_ignore_ascii_case(class))
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(self.record(name, arguments)))
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(self.record("offsetGet", std::slice::from_ref(offset))))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(Ok(self
            .record("offsetExists", std::slice::from_ref(offset))
            .is_truthy()))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        self.record("offsetSet", &[offset.cloned().unwrap_or_default(), value]);
        Some(Ok(()))
    }

    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        self.record("offsetUnset", std::slice::from_ref(offset));
        Some(Ok(()))
    }
}

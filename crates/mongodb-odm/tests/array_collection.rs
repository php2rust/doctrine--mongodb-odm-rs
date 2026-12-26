//! `Doctrine\Common\Collections\ArrayCollection` as a PHP object, which the
//! test documents hold in their properties: collections' `ArrayCollection`
//! behind a lock, shared like PHP's object.
//!
//! Upstream: none

use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_collections::ArrayCollection;

const CLASS: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

const INTERFACES: [&str; 7] = [
    CLASS,
    "Doctrine\\Common\\Collections\\Collection",
    "Doctrine\\Common\\Collections\\ReadableCollection",
    "Doctrine\\Common\\Collections\\Selectable",
    "ArrayAccess",
    "Countable",
    "Traversable",
];

#[derive(Debug)]
struct ArrayCollectionObject(Mutex<ArrayCollection>);

impl ArrayCollectionObject {
    fn lock(&self) -> MutexGuard<'_, ArrayCollection> {
        self.0.lock().expect("no test panicked with the lock")
    }
}

fn key(offset: &Value) -> Key {
    match offset {
        Value::Int(i) => Key::Int(*i),
        other => Key::from(other.to_php_string().expect("a string key")),
    }
}

impl PhpObject for ArrayCollectionObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        INTERFACES.iter().any(|i| i.eq_ignore_ascii_case(class))
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        name.eq_ignore_ascii_case("toArray")
            .then(|| Ok(Value::Array(self.lock().to_array())))
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        Some(Ok(i64::try_from(self.lock().count()).expect("a count")))
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(self.lock().offset_get(&key(offset))))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(Ok(self.lock().offset_exists(&key(offset))))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        Some(self.lock().offset_set(offset.map(key), value))
    }

    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        self.lock().offset_unset(&key(offset));
        Some(Ok(()))
    }
}

/// `new ArrayCollection($elements)`.
pub fn array_collection(elements: impl IntoIterator<Item = Value>) -> Value {
    let elements = ArrayCollection::new(PhpArray::list(elements));
    Value::Object(Arc::new(ArrayCollectionObject(Mutex::new(elements))))
}

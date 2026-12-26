//! `Doctrine\ODM\MongoDB\PersistentCollection`.
//!
//! The collection the ODM puts in a document's `EmbedMany` and `ReferenceMany` properties. It
//! wraps the elements, remembers them as loaded (the snapshot) and tracks
//! whether they changed (dirty).
//!
//! The port loads the elements when the owner is hydrated, so a
//! collection is always initialized (`setInitialized(false)` and lazy
//! loading from the Mongo data are not ported).
//!
//! Upstream: doctrine/mongodb-odm src/PersistentCollection.php src/PersistentCollection/PersistentCollectionInterface.php src/PersistentCollection/PersistentCollectionTrait.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle; the owner is held weakly, as it holds the collection"
)]

use std::sync::{Arc, Mutex, MutexGuard, Weak};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};

use crate::mapping::class_metadata;
use crate::poison::IgnorePoison;
use crate::util;

#[derive(Debug, Default)]
struct State {
    elements: PhpArray,
    snapshot: PhpArray,
    dirty: bool,
    owner: Option<Weak<dyn PhpObject>>,
    mapping: PhpArray,
}

/// `PersistentCollection`.
#[derive(Debug, Default)]
pub struct PersistentCollection {
    state: Mutex<State>,
}

const INTERFACES: [&str; 10] = [
    "Doctrine\\ODM\\MongoDB\\PersistentCollection",
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface",
    "Doctrine\\Common\\Collections\\Collection",
    "Doctrine\\Common\\Collections\\ReadableCollection",
    "Doctrine\\Common\\Collections\\Selectable",
    "ArrayAccess",
    "Countable",
    "IteratorAggregate",
    "Traversable",
    "Stringable",
];

fn same_element(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => util::same(a, b),
        _ => a.identical(b),
    }
}

impl PersistentCollection {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\PersistentCollection";

    /// `new PersistentCollection($coll, $dm, $uow)` with these elements, as
    /// loaded (the snapshot), not dirty.
    pub fn new(mapping: PhpArray, elements: PhpArray) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State {
                snapshot: elements.clone(),
                elements,
                dirty: false,
                owner: None,
                mapping,
            }),
        })
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().ignore_poison()
    }

    /// The collection held by `value`, when it is one.
    pub fn of(value: &Value) -> Option<&Self> {
        value.as_object().and_then(|o| o.downcast_ref::<Self>())
    }

    /// `unwrap()`/`toArray()`: the elements.
    pub fn to_array(&self) -> PhpArray {
        self.lock().elements.clone()
    }

    /// `count()`.
    pub fn count(&self) -> usize {
        self.lock().elements.len()
    }

    /// `isEmpty()`.
    pub fn is_empty(&self) -> bool {
        self.lock().elements.is_empty()
    }

    /// `isDirty()`: changed since the snapshot (also when the elements
    /// differ from it without a recorded change).
    pub fn is_dirty(&self) -> bool {
        let state = self.lock();
        if state.dirty {
            return true;
        }
        if state.elements.len() != state.snapshot.len() {
            return true;
        }
        !state
            .elements
            .iter()
            .zip(state.snapshot.iter())
            .all(|((k1, v1), (k2, v2))| k1 == k2 && same_element(v1, v2))
    }

    /// `setDirty($dirty)`.
    pub fn set_dirty(&self, dirty: bool) {
        self.lock().dirty = dirty;
    }

    /// `setOwner($document, $mapping)`.
    pub fn set_owner(&self, owner: &Object, mapping: PhpArray) {
        let mut state = self.lock();
        state.owner = Some(Arc::downgrade(owner));
        state.mapping = mapping;
    }

    /// `getOwner()`.
    pub fn get_owner(&self) -> Option<Object> {
        self.lock().owner.as_ref().and_then(Weak::upgrade)
    }

    /// `getMapping()`.
    pub fn get_mapping(&self) -> PhpArray {
        self.lock().mapping.clone()
    }

    /// `takeSnapshot()`: the elements become the snapshot (re-indexed for
    /// list strategies), not dirty.
    pub fn take_snapshot(&self) {
        let mut state = self.lock();
        let strategy = util::string(&state.mapping, "strategy");
        if strategy.as_deref().is_some_and(class_metadata::is_list) {
            state.elements = PhpArray::list(state.elements.values().cloned());
        }
        state.snapshot = state.elements.clone();
        state.dirty = false;
    }

    /// `clearSnapshot()`.
    pub fn clear_snapshot(&self) {
        let mut state = self.lock();
        state.snapshot = PhpArray::new();
        state.dirty = !state.elements.is_empty();
    }

    /// `getSnapshot()`.
    pub fn get_snapshot(&self) -> PhpArray {
        self.lock().snapshot.clone()
    }

    /// `getDeletedDocuments()`: objects of the snapshot no longer in the
    /// collection.
    pub fn get_deleted_documents(&self) -> Vec<Object> {
        let state = self.lock();
        state
            .snapshot
            .values()
            .filter_map(Value::as_object)
            .filter(|old| {
                !state
                    .elements
                    .values()
                    .filter_map(Value::as_object)
                    .any(|new| util::same(old, new))
            })
            .cloned()
            .collect()
    }

    /// `getInsertedDocuments()`: objects not in the snapshot.
    pub fn get_inserted_documents(&self) -> Vec<Object> {
        let state = self.lock();
        state
            .elements
            .values()
            .filter_map(Value::as_object)
            .filter(|new| {
                !state
                    .snapshot
                    .values()
                    .filter_map(Value::as_object)
                    .any(|old| util::same(old, new))
            })
            .cloned()
            .collect()
    }

    /// `add($element)`.
    pub fn add(&self, element: Value) {
        let mut state = self.lock();
        let _ = state.elements.push(element);
        state.dirty = true;
    }

    /// `set($key, $value)`.
    pub fn set(&self, key: Key, value: Value) {
        let mut state = self.lock();
        state.elements.insert(key, value);
        state.dirty = true;
    }

    /// `remove($key)`: the removed element, or `null`.
    pub fn remove(&self, key: &Key) -> Value {
        let mut state = self.lock();
        let removed = state.elements.remove(key);
        if removed.is_some() {
            state.dirty = true;
        }
        drop(state);
        removed.unwrap_or_default()
    }

    /// `removeElement($element)`.
    pub fn remove_element(&self, element: &Value) -> bool {
        let mut state = self.lock();
        let key = state
            .elements
            .iter()
            .find(|(_, v)| same_element(v, element))
            .map(|(k, _)| k.clone());
        let found = key.is_some_and(|key| state.elements.remove(&key).is_some());
        if found {
            state.dirty = true;
        }
        drop(state);
        found
    }

    /// `clear()`.
    pub fn clear(&self) {
        let mut state = self.lock();
        if state.elements.is_empty() {
            return;
        }
        state.elements = PhpArray::new();
        state.dirty = true;
    }

    /// `contains($element)`.
    pub fn contains(&self, element: &Value) -> bool {
        self.lock()
            .elements
            .values()
            .any(|v| same_element(v, element))
    }

    /// `get($key)`.
    pub fn get(&self, key: &Key) -> Value {
        self.lock().elements.get(key).cloned().unwrap_or_default()
    }
}

fn key_of(value: &Value) -> Result<Key, Thrown> {
    Ok(match value {
        Value::Int(i) => Key::Int(*i),
        other => Key::from(util::to_string(other)?),
    })
}

impl PhpObject for PersistentCollection {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        INTERFACES.iter().any(|c| c.eq_ignore_ascii_case(class))
    }

    fn methods(&self) -> Vec<String> {
        [
            "add",
            "clear",
            "contains",
            "containsKey",
            "count",
            "first",
            "get",
            "getDeletedDocuments",
            "getInsertedDocuments",
            "getKeys",
            "getSnapshot",
            "getValues",
            "indexOf",
            "isDirty",
            "isEmpty",
            "isInitialized",
            "last",
            "remove",
            "removeElement",
            "set",
            "setDirty",
            "takeSnapshot",
            "toArray",
            "unwrap",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let argument = |i: usize| arguments.get(i).cloned().unwrap_or_default();
        let objects =
            |list: Vec<Object>| Value::Array(PhpArray::list(list.into_iter().map(Value::Object)));
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "add" => {
                self.add(argument(0));
                Value::Bool(true)
            }
            "clear" => {
                self.clear();
                Value::Null
            }
            "contains" => Value::Bool(self.contains(&argument(0))),
            "containskey" => match key_of(&argument(0)) {
                Ok(key) => Value::Bool(self.lock().elements.contains_key(&key)),
                Err(error) => return Some(Err(error)),
            },
            "count" => Value::Int(i64::try_from(self.count()).unwrap_or(i64::MAX)),
            "first" => self
                .lock()
                .elements
                .values()
                .next()
                .cloned()
                .unwrap_or(Value::Bool(false)),
            "last" => self
                .lock()
                .elements
                .values()
                .last()
                .cloned()
                .unwrap_or(Value::Bool(false)),
            "get" => match key_of(&argument(0)) {
                Ok(key) => self.get(&key),
                Err(error) => return Some(Err(error)),
            },
            "getdeleteddocuments" => objects(self.get_deleted_documents()),
            "getinserteddocuments" => objects(self.get_inserted_documents()),
            "getkeys" => Value::Array(PhpArray::list(self.lock().elements.keys().map(
                |k| match k {
                    Key::Int(i) => Value::Int(*i),
                    Key::Str(s) => Value::String(s.clone()),
                },
            ))),
            "getsnapshot" => Value::Array(self.get_snapshot()),
            "getvalues" => Value::Array(PhpArray::list(self.lock().elements.values().cloned())),
            "indexof" => {
                let element = argument(0);
                self.lock()
                    .elements
                    .iter()
                    .find(|(_, v)| same_element(v, &element))
                    .map_or(Value::Bool(false), |(k, _)| match k {
                        Key::Int(i) => Value::Int(*i),
                        Key::Str(s) => Value::String(s.clone()),
                    })
            }
            "isdirty" => Value::Bool(self.is_dirty()),
            "isempty" => Value::Bool(self.is_empty()),
            "isinitialized" => Value::Bool(true),
            "remove" => match key_of(&argument(0)) {
                Ok(key) => self.remove(&key),
                Err(error) => return Some(Err(error)),
            },
            "removeelement" => Value::Bool(self.remove_element(&argument(0))),
            "set" => match key_of(&argument(0)) {
                Ok(key) => {
                    self.set(key, argument(1));
                    Value::Null
                }
                Err(error) => return Some(Err(error)),
            },
            "setdirty" => {
                self.set_dirty(argument(0).is_truthy());
                Value::Null
            }
            "takesnapshot" => {
                self.take_snapshot();
                Value::Null
            }
            "toarray" | "unwrap" => Value::Array(self.to_array()),
            _ => return None,
        }))
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(key_of(offset).map(|key| self.get(&key)))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(key_of(offset).map(|key| util::isset_key(&self.lock().elements, &key)))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        Some(match offset {
            None => {
                self.add(value);
                Ok(())
            }
            Some(offset) => key_of(offset).map(|key| self.set(key, value)),
        })
    }

    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        Some(key_of(offset).map(|key| {
            self.remove(&key);
        }))
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        Some(Ok(i64::try_from(self.count()).unwrap_or(i64::MAX)))
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        Some(Ok(self
            .lock()
            .elements
            .iter()
            .map(|(k, v)| {
                let key = match k {
                    Key::Int(i) => Value::Int(*i),
                    Key::Str(s) => Value::String(s.clone()),
                };
                (key, v.clone())
            })
            .collect()))
    }
}

/// The elements of a collection value: a PHP array, a
/// `PersistentCollection`, or another traversable object (`Collection`).
pub fn elements_of(value: &Value) -> Result<PhpArray, Thrown> {
    match value {
        Value::Null => Ok(PhpArray::new()),
        Value::Array(array) => Ok(array.clone()),
        Value::Object(object) => {
            if let Some(collection) = object.downcast_ref::<PersistentCollection>() {
                return Ok(collection.to_array());
            }
            if let Some(result) = object.call_method("toArray", &[]) {
                return match result? {
                    Value::Array(array) => Ok(array),
                    other => Ok(PhpArray::list([other])),
                };
            }
            if let Some(entries) = object.traverse() {
                let mut array = PhpArray::new();
                for (key, value) in entries? {
                    array.insert(key_of(&key)?, value);
                }
                return Ok(array);
            }
            Err(Thrown::new(
                "TypeError",
                format!("Expected a collection, {} given", value.debug_type()),
                0,
            ))
        }
        other => Ok(PhpArray::list([other.clone()])),
    }
}

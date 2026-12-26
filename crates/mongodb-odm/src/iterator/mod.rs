//! `Doctrine\ODM\MongoDB\Iterator`: the iterators a query, an aggregation
//! or `findBy()` gives.
//!
//! They are PHP's `\Iterator`s ([`PhpIterator`]) with a `toArray()`. PHP
//! code that gets one as a value gets a [`ResultIteratorObject`].
//!
//! Upstream: doctrine/mongodb-odm src/Iterator/Iterator.php src/Iterator/IterableResult.php

use std::fmt;
#[expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]
use std::sync::Arc;
use std::sync::{Mutex, MutexGuard};

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};

use crate::poison::IgnorePoison;
use crate::util;

mod caching_iterator;
mod hydrating_iterator;
mod priming_iterator;
mod unrewindable_iterator;

pub use caching_iterator::CachingIterator;
pub use hydrating_iterator::HydratingIterator;
pub use priming_iterator::PrimingIterator;
pub use unrewindable_iterator::UnrewindableIterator;

/// `Doctrine\ODM\MongoDB\Iterator\Iterator`.
pub trait ResultIterator: PhpIterator + Send {
    /// `toArray()`.
    ///
    /// # Errors
    ///
    /// What the iterator throws.
    fn to_array(&mut self) -> Result<PhpArray, Thrown>;

    /// The PHP class of the iterator.
    fn class(&self) -> &'static str;

    /// `count()`, for an iterator that is `Countable`.
    fn count(&mut self) -> Option<Result<i64, Thrown>> {
        None
    }

    /// `toArray()`, as the objects in it.
    ///
    /// # Errors
    ///
    /// What the iterator throws.
    fn to_objects(&mut self) -> Result<Vec<Object>, Thrown> {
        Ok(self
            .to_array()?
            .values()
            .filter_map(Value::as_object)
            .cloned()
            .collect())
    }
}

/// `Doctrine\ODM\MongoDB\Iterator\IterableResult`: a query that gives an
/// iterator (`Query`, `Aggregation`).
pub trait IterableResult {
    /// `getIterator()`.
    ///
    /// # Errors
    ///
    /// What running the query throws.
    fn get_iterator(&mut self) -> Result<&mut dyn ResultIterator, Thrown>;

    /// `getSingleResult()`: the first result, or `null`.
    ///
    /// # Errors
    ///
    /// What running the query throws.
    fn get_single_result(&self) -> Result<Value, Thrown>;
}

/// `iterator_to_array($iterator)`.
pub(crate) fn iterator_to_array(iterator: &mut dyn PhpIterator) -> Result<PhpArray, Thrown> {
    iterator.rewind()?;
    let mut array = PhpArray::new();
    while iterator.valid()? {
        let value = iterator.current()?;
        let key = iterator.key()?;
        array.insert(key_of(&key)?, value);
        iterator.next()?;
    }
    Ok(array)
}

/// The array key a value is.
pub(crate) fn key_of(key: &Value) -> Result<Key, Thrown> {
    match Key::from_value(key) {
        Some(key) => Ok(key),
        None => Ok(Key::from(util::to_string(key)?)),
    }
}

/// `new IteratorIterator($iterator)`: it keeps the current element until
/// the next move.
pub(crate) struct IteratorIterator {
    inner: Box<dyn PhpIterator + Send>,
    /// The key and the value, or `None` at the end.
    current: Option<(Value, Value)>,
}

impl fmt::Debug for IteratorIterator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IteratorIterator")
            .field("current", &self.current)
            .finish_non_exhaustive()
    }
}

impl IteratorIterator {
    /// The iterator, rewound.
    pub(crate) fn rewound(inner: Box<dyn PhpIterator + Send>) -> Result<Self, Thrown> {
        let mut this = Self {
            inner,
            current: None,
        };
        this.rewind()?;
        Ok(this)
    }

    fn fetch(&mut self) -> Result<(), Thrown> {
        self.current = None;
        if self.inner.valid()? {
            let value = self.inner.current()?;
            self.current = Some((self.inner.key()?, value));
        }
        Ok(())
    }

    pub(crate) fn rewind(&mut self) -> Result<(), Thrown> {
        self.current = None;
        self.inner.rewind()?;
        self.fetch()
    }

    pub(crate) fn next(&mut self) -> Result<(), Thrown> {
        self.current = None;
        self.inner.next()?;
        self.fetch()
    }

    pub(crate) const fn valid(&self) -> bool {
        self.current.is_some()
    }

    pub(crate) fn key(&self) -> Value {
        self.current
            .as_ref()
            .map_or(Value::Null, |(key, _)| key.clone())
    }

    pub(crate) fn current(&self) -> Value {
        self.current
            .as_ref()
            .map_or(Value::Null, |(_, value)| value.clone())
    }
}

pub(crate) fn destroyed() -> Thrown {
    Thrown::new("RuntimeException", "Iterator has already been destroyed", 0)
}

/// A [`ResultIterator`] as a PHP object: what a repository method returns.
pub struct ResultIteratorObject {
    class: &'static str,
    inner: Mutex<Box<dyn ResultIterator>>,
}

impl fmt::Debug for ResultIteratorObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResultIteratorObject")
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

impl ResultIteratorObject {
    /// The iterator as a value.
    #[expect(
        clippy::disallowed_types,
        reason = "a PHP object is a handle shared by every variable that holds it"
    )]
    pub fn value(iterator: Box<dyn ResultIterator>) -> Value {
        Value::Object(Arc::new(Self {
            class: iterator.class(),
            inner: Mutex::new(iterator),
        }))
    }

    /// The iterator, locked.
    pub fn lock(&self) -> MutexGuard<'_, Box<dyn ResultIterator>> {
        self.inner.lock().ignore_poison()
    }
}

impl PhpObject for ResultIteratorObject {
    fn class(&self) -> &str {
        self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        let countable =
            class.eq_ignore_ascii_case("Countable") && self.class.ends_with("\\CachingIterator");
        countable
            || [
                self.class,
                "Doctrine\\ODM\\MongoDB\\Iterator\\Iterator",
                "Iterator",
                "Traversable",
            ]
            .iter()
            .any(|known| known.eq_ignore_ascii_case(class))
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        self.lock().count()
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let mut iterator = self.lock();
        Some(match name.to_ascii_lowercase().as_str() {
            "toarray" => iterator.to_array().map(Value::Array),
            "current" => iterator.current(),
            "key" => iterator.key(),
            "next" => iterator.next().map(|()| Value::Null),
            "rewind" => iterator.rewind().map(|()| Value::Null),
            "valid" => iterator.valid().map(Value::Bool),
            "count" => iterator.count()?.map(Value::Int),
            _ => return None,
        })
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        Some(iterator_to_array(&mut **self.lock()).map(|array| {
            array
                .iter()
                .map(|(key, value)| (key.to_value(), value.clone()))
                .collect()
        }))
    }
}

/// A [`ResultIterator`] value (a [`ResultIteratorObject`]) as an iterator.
pub(crate) struct SharedIterator(pub(crate) Object);

impl SharedIterator {
    fn lock(&self) -> Result<MutexGuard<'_, Box<dyn ResultIterator>>, Thrown> {
        self.0
            .downcast_ref::<ResultIteratorObject>()
            .map(ResultIteratorObject::lock)
            .ok_or_else(destroyed)
    }
}

impl PhpIterator for SharedIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.lock()?.rewind()
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        self.lock()?.valid()
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        self.lock()?.current()
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        self.lock()?.key()
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.lock()?.next()
    }
}

impl ResultIterator for SharedIterator {
    fn count(&mut self) -> Option<Result<i64, Thrown>> {
        self.lock()
            .map_or_else(|thrown| Some(Err(thrown)), |mut iterator| iterator.count())
    }

    fn to_array(&mut self) -> Result<PhpArray, Thrown> {
        self.lock()?.to_array()
    }

    fn class(&self) -> &'static str {
        self.0
            .downcast_ref::<ResultIteratorObject>()
            .map_or("", |iterator| iterator.class)
    }
}

/// `$object instanceof Iterator`: this object as an iterator of results.
pub(crate) fn result_iterator(object: &Object) -> Option<Box<dyn ResultIterator>> {
    object.downcast_ref::<ResultIteratorObject>()?;
    Some(Box::new(SharedIterator(object.clone())))
}

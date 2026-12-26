//! `CachingIterator`: it keeps the elements it got, so that a result can be
//! read again.
//!
//! Upstream: doctrine/mongodb-odm src/Iterator/CachingIterator.php

use std::collections::HashMap;

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use super::{IteratorIterator, ResultIterator, key_of};

/// `CachingIterator`.
#[derive(Debug)]
pub struct CachingIterator {
    items: Vec<(Key, Value)>,
    /// The place of each key in `items`.
    places: HashMap<Key, usize>,
    /// The internal pointer of `items`.
    position: usize,
    iterator: Option<IteratorIterator>,
    iterator_advanced: bool,
}

impl CachingIterator {
    /// `new CachingIterator($iterator)`: it reads the first element.
    ///
    /// # Errors
    ///
    /// What the iterator throws.
    pub fn new(iterator: Box<dyn PhpIterator + Send>) -> Result<Self, Thrown> {
        let mut this = Self {
            items: Vec::new(),
            places: HashMap::new(),
            position: 0,
            iterator: Some(IteratorIterator::rewound(iterator)?),
            iterator_advanced: false,
        };
        this.store_current_item()?;
        Ok(this)
    }

    /// `count()`: it reads every element; the position stays.
    ///
    /// # Errors
    ///
    /// What the iterator throws.
    pub fn count(&mut self) -> Result<usize, Thrown> {
        let position = self.position;
        self.exhaust_iterator()?;
        self.position = position;
        Ok(self.items.len())
    }

    fn advance(&mut self) -> Result<(), Thrown> {
        if let Some(iterator) = &mut self.iterator {
            iterator.next()?;
            self.store_current_item()?;
            self.iterator_advanced = true;
        }
        if self.position < self.items.len() {
            self.position += 1;
        }
        Ok(())
    }

    fn exhaust_iterator(&mut self) -> Result<(), Thrown> {
        while self.iterator.is_some() {
            self.advance()?;
        }
        Ok(())
    }

    fn store_current_item(&mut self) -> Result<(), Thrown> {
        let Some(iterator) = &self.iterator else {
            return Ok(());
        };
        let key = iterator.key();
        if key.is_null() {
            self.iterator = None;
            return Ok(());
        }
        let value = iterator.current();
        let key = key_of(&key)?;
        if let Some(place) = self.places.get(&key) {
            self.items[*place].1 = value;
        } else {
            self.places.insert(key.clone(), self.items.len());
            self.items.push((key, value));
        }
        Ok(())
    }
}

impl PhpIterator for CachingIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        // If the iterator has advanced, exhaust it now so that future
        // iteration can rely on the cache.
        if self.iterator_advanced {
            self.exhaust_iterator()?;
        }
        self.position = 0;
        Ok(())
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        Ok(self.position < self.items.len())
    }

    /// `current()`: `false` after the last element.
    fn current(&mut self) -> Result<Value, Thrown> {
        Ok(self
            .items
            .get(self.position)
            .map_or(Value::Bool(false), |(_, value)| value.clone()))
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        Ok(self
            .items
            .get(self.position)
            .map_or(Value::Null, |(key, _)| key.to_value()))
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.advance()
    }
}

impl ResultIterator for CachingIterator {
    fn count(&mut self) -> Option<Result<i64, Thrown>> {
        Some(Self::count(self).map(|count| i64::try_from(count).unwrap_or(i64::MAX)))
    }

    fn to_array(&mut self) -> Result<PhpArray, Thrown> {
        self.exhaust_iterator()?;
        let mut array = PhpArray::new();
        for (key, value) in &self.items {
            array.insert(key.clone(), value.clone());
        }
        Ok(array)
    }

    fn class(&self) -> &'static str {
        "Doctrine\\ODM\\MongoDB\\Iterator\\CachingIterator"
    }
}

//! `UnrewindableIterator`: it reads a result once and keeps nothing.
//!
//! Upstream: doctrine/mongodb-odm src/Iterator/UnrewindableIterator.php

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

use super::{IteratorIterator, ResultIterator, destroyed, key_of};

const CLASS: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\UnrewindableIterator";

/// `UnrewindableIterator`.
#[derive(Debug)]
pub struct UnrewindableIterator {
    iterator: Option<IteratorIterator>,
    iterator_advanced: bool,
}

impl UnrewindableIterator {
    /// `new UnrewindableIterator($iterator)`.
    ///
    /// # Errors
    ///
    /// What the iterator throws.
    pub fn new(iterator: Box<dyn PhpIterator + Send>) -> Result<Self, Thrown> {
        Ok(Self {
            iterator: Some(IteratorIterator::rewound(iterator)?),
            iterator_advanced: false,
        })
    }

    fn prevent_rewinding(&self, method: &str) -> Result<(), Thrown> {
        if self.iterator_advanced {
            return Err(Thrown::new(
                "LogicException",
                format!("Cannot call {CLASS}::{method} for iterator that already yielded results"),
                0,
            ));
        }
        Ok(())
    }
}

impl PhpIterator for UnrewindableIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.prevent_rewinding("rewind")
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        Ok(self.iterator.as_ref().is_some_and(IteratorIterator::valid))
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        self.iterator
            .as_ref()
            .map(IteratorIterator::current)
            .ok_or_else(destroyed)
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        Ok(self
            .iterator
            .as_ref()
            .map_or(Value::Null, IteratorIterator::key))
    }

    fn next(&mut self) -> Result<(), Thrown> {
        let Some(iterator) = &mut self.iterator else {
            return Ok(());
        };
        iterator.next()?;
        self.iterator_advanced = true;
        if !iterator.valid() {
            self.iterator = None;
        }
        Ok(())
    }
}

impl ResultIterator for UnrewindableIterator {
    fn to_array(&mut self) -> Result<PhpArray, Thrown> {
        self.prevent_rewinding("toArray")?;
        self.iterator_advanced = true;
        let mut iterator = self.iterator.take().ok_or_else(destroyed)?;
        // `iterator_to_array()` rewinds, which a cursor permits only at the
        // first element: that is where this one is.
        let mut array = PhpArray::new();
        while iterator.valid() {
            array.insert(key_of(&iterator.key())?, iterator.current());
            iterator.next()?;
        }
        Ok(array)
    }

    fn class(&self) -> &'static str {
        CLASS
    }
}

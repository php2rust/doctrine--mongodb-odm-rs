//! `HydratingIterator`: it makes a document of each result.
//!
//! Upstream: doctrine/mongodb-odm src/Iterator/HydratingIterator.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{Thrown, Value};

use super::IteratorIterator;
use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::ClassMetadata;
use crate::unit_of_work::Hints;

/// `HydratingIterator`.
#[derive(Debug)]
pub struct HydratingIterator {
    iterator: IteratorIterator,
    dm: Arc<DocumentManager>,
    class: Arc<ClassMetadata>,
    hints: Hints,
}

impl HydratingIterator {
    /// `new HydratingIterator($traversable, $unitOfWork, $class,
    /// $unitOfWorkHints)`, with the document manager of the unit of work.
    ///
    /// # Errors
    ///
    /// What the iterator throws.
    pub fn new(
        iterator: Box<dyn PhpIterator + Send>,
        dm: Arc<DocumentManager>,
        class: Arc<ClassMetadata>,
        hints: Hints,
    ) -> Result<Self, Thrown> {
        Ok(Self {
            iterator: IteratorIterator::rewound(iterator)?,
            dm,
            class,
            hints,
        })
    }
}

impl PhpIterator for HydratingIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.iterator.rewind()
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        Ok(self.iterator.valid())
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        let Value::Array(data) = self.iterator.current() else {
            return Ok(Value::Null);
        };
        self.dm
            .get_unit_of_work()
            .get_or_create_document(self.class.name(), &data, &self.hints, None)
            .map(Value::Object)
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        Ok(self.iterator.key())
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.iterator.next()
    }
}

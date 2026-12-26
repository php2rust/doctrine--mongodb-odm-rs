//! `PrimingIterator`: it loads the references of the documents in one
//! query for each class, on the first `current()`.
//!
//! Upstream: doctrine/mongodb-odm src/Iterator/PrimingIterator.php

#![expect(clippy::disallowed_types, reason = "metadata is shared")]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

use super::{ResultIterator, iterator_to_array};
use crate::mapping::class_metadata::ClassMetadata;
use crate::query::reference_primer::{Primers, ReferencePrimer};
use crate::unit_of_work::Hints;

/// `PrimingIterator`.
pub struct PrimingIterator {
    iterator: Box<dyn PhpIterator + Send>,
    class: Arc<ClassMetadata>,
    reference_primer: ReferencePrimer,
    primers: Primers,
    hints: Hints,
    references_primed: bool,
}

impl fmt::Debug for PrimingIterator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PrimingIterator")
            .field("class", &self.class)
            .field("references_primed", &self.references_primed)
            .finish_non_exhaustive()
    }
}

impl PrimingIterator {
    /// `new PrimingIterator($iterator, $class, $referencePrimer, $primers,
    /// $unitOfWorkHints)`.
    pub fn new(
        iterator: Box<dyn PhpIterator + Send>,
        class: Arc<ClassMetadata>,
        reference_primer: ReferencePrimer,
        primers: Primers,
        hints: Hints,
    ) -> Self {
        Self {
            iterator,
            class,
            reference_primer,
            primers,
            hints,
            references_primed: false,
        }
    }

    fn prime_references(&mut self) -> Result<(), Thrown> {
        if self.references_primed || self.primers.is_empty() {
            return Ok(());
        }
        self.references_primed = true;
        for (field_name, primer) in self.primers.clone() {
            let documents: Vec<Value> = iterator_to_array(&mut *self.iterator)?
                .values()
                .cloned()
                .collect();
            self.reference_primer.prime_references(
                &self.class,
                &documents,
                &field_name,
                &self.hints,
                primer.as_ref(),
            )?;
        }
        self.iterator.rewind()
    }
}

impl PhpIterator for PrimingIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.iterator.rewind()
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        self.iterator.valid()
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        self.prime_references()?;
        self.iterator.current()
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        self.iterator.key()
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.iterator.next()
    }
}

impl ResultIterator for PrimingIterator {
    fn to_array(&mut self) -> Result<PhpArray, Thrown> {
        iterator_to_array(self)
    }

    fn class(&self) -> &'static str {
        "Doctrine\\ODM\\MongoDB\\Iterator\\PrimingIterator"
    }
}

//! `BsonFilter`: criteria that the filter collection adds to each query.
//!
//! A filter class is a type with [`BsonFilter`]. Upstream makes the filter
//! from its class name; the configuration keeps a [`FilterClass`] with the
//! name and the function that makes it.
//!
//! Upstream: doctrine/mongodb-odm src/Query/Filter/BsonFilter.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and the filters are shared"
)]

use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::ClassMetadata;
use crate::mongodb_exception;
use crate::poison::IgnorePoison;

/// The parameters of a filter (`$parameters`).
#[derive(Debug, Default)]
pub struct FilterParameters(Mutex<PhpArray>);

impl FilterParameters {
    /// `setParameter($name, $value)`.
    pub fn set_parameter(&self, name: &str, value: impl Into<Value>) -> &Self {
        self.0.lock().ignore_poison().insert(name, value.into());
        self
    }

    /// `$this->parameters`: all the parameters.
    pub fn all(&self) -> PhpArray {
        self.0.lock().ignore_poison().clone()
    }

    /// `getParameter($name)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a parameter that is not set.
    pub fn get_parameter(&self, name: &str) -> Result<Value, Thrown> {
        self.0
            .lock()
            .ignore_poison()
            .get(&Key::from(name))
            .cloned()
            .ok_or_else(|| {
                mongodb_exception::invalid_argument(format!(
                    "Filter parameter '{name}' is not set."
                ))
            })
    }
}

/// `BsonFilter`.
pub trait BsonFilter: fmt::Debug + Send + Sync {
    /// `$filter::class`.
    #[expect(
        clippy::unnecessary_literal_bound,
        reason = "a filter of a project can give a name that it holds"
    )]
    fn class(&self) -> &str {
        "Doctrine\\ODM\\MongoDB\\Query\\Filter\\BsonFilter"
    }

    /// The parameters: `setParameter()` and `getParameter()`.
    fn parameters(&self) -> &FilterParameters;

    /// `addFilterCriteria($class)`: the criteria of the filter for a class,
    /// or an empty array.
    ///
    /// # Errors
    ///
    /// What the filter throws.
    fn add_filter_criteria(&self, class: &ClassMetadata) -> Result<PhpArray, Thrown>;
}

/// `new $className($dm)` of a filter class.
pub type FilterConstructor =
    Arc<dyn Fn(&Arc<DocumentManager>) -> Arc<dyn BsonFilter> + Send + Sync>;

/// A filter class of the configuration (`addFilter($name, $className,
/// $parameters)`).
#[derive(Clone)]
pub struct FilterClass {
    /// The PHP class name.
    pub class_name: String,
    /// `new $className($dm)`.
    pub create: FilterConstructor,
    /// The parameters that the new filter gets.
    pub parameters: PhpArray,
}

impl fmt::Debug for FilterClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilterClass")
            .field("class_name", &self.class_name)
            .field("parameters", &self.parameters)
            .finish_non_exhaustive()
    }
}

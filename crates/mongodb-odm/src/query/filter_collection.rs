//! `FilterCollection`: the enabled filters of a document manager.
//!
//! Upstream: doctrine/mongodb-odm src/Query/FilterCollection.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and the filters are shared"
)]

use std::sync::{Arc, Mutex, Weak};

use php2rs_compatibility_tools::value::{PhpArray, Thrown};

use super::{BsonFilter, CriteriaMerger};
use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::ClassMetadata;
use crate::poison::IgnorePoison;
use crate::{mongodb_exception, util};

/// The enabled filters, by name.
type Enabled = Vec<(String, Arc<dyn BsonFilter>)>;

/// `FilterCollection`.
#[derive(Debug)]
pub struct FilterCollection {
    dm: Weak<DocumentManager>,
    enabled_filters: Mutex<Enabled>,
}

impl FilterCollection {
    /// `new FilterCollection($dm)`.
    pub const fn new(dm: Weak<DocumentManager>) -> Self {
        Self {
            dm,
            enabled_filters: Mutex::new(Vec::new()),
        }
    }

    fn dm(&self) -> Result<Arc<DocumentManager>, Thrown> {
        self.dm
            .upgrade()
            .ok_or_else(mongodb_exception::document_manager_closed)
    }

    /// `getEnabledFilters()`.
    pub fn get_enabled_filters(&self) -> Vec<(String, Arc<dyn BsonFilter>)> {
        self.enabled_filters.lock().ignore_poison().clone()
    }

    /// `enable($name)`: the filter, made with the parameters of the
    /// configuration when it was not enabled.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a filter that the configuration does
    /// not have.
    pub fn enable(&self, name: &str) -> Result<Arc<dyn BsonFilter>, Thrown> {
        let dm = self.dm()?;
        let configuration = dm.get_configuration();
        let Some(class) = configuration.get_filter(name) else {
            return Err(mongodb_exception::invalid_argument(format!(
                "Filter '{name}' does not exist."
            )));
        };
        if !self.is_enabled(name) {
            let filter = (class.create)(&dm);
            for (parameter, value) in class.parameters.iter() {
                filter
                    .parameters()
                    .set_parameter(&util::key_string(parameter), value.clone());
            }
            self.enabled_filters
                .lock()
                .ignore_poison()
                .push((name.to_owned(), filter));
        }
        self.get_filter(name)
    }

    /// `disable($name)`: the filter that was enabled.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a filter that is not enabled.
    pub fn disable(&self, name: &str) -> Result<Arc<dyn BsonFilter>, Thrown> {
        let filter = self.get_filter(name)?;
        self.enabled_filters
            .lock()
            .ignore_poison()
            .retain(|(enabled, _)| enabled != name);
        Ok(filter)
    }

    /// `getFilter($name)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a filter that is not enabled.
    pub fn get_filter(&self, name: &str) -> Result<Arc<dyn BsonFilter>, Thrown> {
        self.enabled_filters
            .lock()
            .ignore_poison()
            .iter()
            .find(|(enabled, _)| enabled == name)
            .map(|(_, filter)| filter.clone())
            .ok_or_else(|| {
                mongodb_exception::invalid_argument(format!("Filter '{name}' is not enabled."))
            })
    }

    /// `has($name)`: whether the configuration has the filter.
    pub fn has(&self, name: &str) -> bool {
        self.dm
            .upgrade()
            .is_some_and(|dm| dm.get_configuration().get_filter(name).is_some())
    }

    /// `isEnabled($name)`.
    pub fn is_enabled(&self, name: &str) -> bool {
        self.enabled_filters
            .lock()
            .ignore_poison()
            .iter()
            .any(|(enabled, _)| enabled == name)
    }

    /// `getFilterCriteria($class)`: the criteria of the enabled filters.
    ///
    /// # Errors
    ///
    /// What a filter throws.
    pub fn get_filter_criteria(&self, class: &ClassMetadata) -> Result<PhpArray, Thrown> {
        let criterias = self
            .get_enabled_filters()
            .iter()
            .map(|(_, filter)| filter.add_filter_criteria(class))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(CriteriaMerger::merge(criterias))
    }
}

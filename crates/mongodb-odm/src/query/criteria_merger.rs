//! `CriteriaMerger`: it joins query criteria with `$and`.
//!
//! Upstream: doctrine/mongodb-odm src/Query/CriteriaMerger.php

use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `CriteriaMerger`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CriteriaMerger;

impl CriteriaMerger {
    /// `merge(...$criterias)`: the criteria that are not empty, joined with
    /// `$and` when there is more than one.
    pub fn merge(criterias: impl IntoIterator<Item = PhpArray>) -> PhpArray {
        let mut criterias: Vec<PhpArray> = criterias
            .into_iter()
            .filter(|criteria| !criteria.is_empty())
            .collect();
        if criterias.len() < 2 {
            return criterias.pop().unwrap_or_default();
        }
        let mut merged = PhpArray::new();
        merged.insert(
            "$and",
            Value::Array(PhpArray::list(criterias.into_iter().map(Value::Array))),
        );
        merged
    }
}

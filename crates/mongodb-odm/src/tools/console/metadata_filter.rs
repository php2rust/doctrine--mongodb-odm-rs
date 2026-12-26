//! `Doctrine\ODM\MongoDB\Tools\Console\MetadataFilter`: the metadata of
//! the classes whose names contain one of the filters. PHP's iterator class
//! itself is not ported.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/MetadataFilter.php

#![expect(
    clippy::disallowed_types,
    reason = "the metadata factory shares the metadata"
)]

use std::sync::Arc;

use crate::mapping::class_metadata::ClassMetadata;

/// `MetadataFilter::filter($metadatas, $filter)`: all of them without a
/// filter.
pub fn filter<S: AsRef<str>>(
    metadatas: Vec<Arc<ClassMetadata>>,
    filter: &[S],
) -> Vec<Arc<ClassMetadata>> {
    metadatas
        .into_iter()
        .filter(|metadata| {
            filter.is_empty()
                || filter
                    .iter()
                    .any(|filter| metadata.name().contains(filter.as_ref()))
        })
        .collect()
}

//! `SchemaException`: errors about the schema of the database.
//!
//! Upstream: doctrine/mongodb-odm src/SchemaException.php

use php2rs_compatibility_tools::value::Thrown;

/// `Doctrine\ODM\MongoDB\SchemaException`, a `RuntimeException`.
pub const SCHEMA_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\SchemaException";

/// `SchemaException::missingSearchIndex($documentClass, $missingIndexes)`.
pub(crate) fn missing_search_index(document_class: &str, missing_indexes: &[String]) -> Thrown {
    Thrown::new(
        SCHEMA_EXCEPTION,
        format!(
            "The document class \"{document_class}\" is missing the following search index(es): \"{}\"",
            missing_indexes.join("\", \"")
        ),
        0,
    )
}

/// `SchemaException::searchIndexNotFound($namespace, $indexName)`.
pub(crate) fn search_index_not_found(namespace: &str, index_name: &str) -> Thrown {
    Thrown::new(
        SCHEMA_EXCEPTION,
        format!(
            "The search index \"{index_name}\" of the collection \"{namespace}\" is not found."
        ),
        0,
    )
}

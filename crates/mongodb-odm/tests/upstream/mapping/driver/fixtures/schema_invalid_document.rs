//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/SchemaInvalidDocument.php

use crate::php::*;

const SCHEMA_INVALID_DOCUMENT: &str = "TestDocuments\\SchemaInvalidDocument";

/// The classes of the file.
pub fn declare() {
    class(SCHEMA_INVALID_DOCUMENT).declare();
}

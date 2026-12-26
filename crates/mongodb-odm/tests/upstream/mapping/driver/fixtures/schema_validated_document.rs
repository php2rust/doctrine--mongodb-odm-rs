//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/SchemaValidatedDocument.php

use crate::php::*;

const SCHEMA_VALIDATED_DOCUMENT: &str = "TestDocuments\\SchemaValidatedDocument";

/// The classes of the file.
pub fn declare() {
    class(SCHEMA_VALIDATED_DOCUMENT).declare();
}

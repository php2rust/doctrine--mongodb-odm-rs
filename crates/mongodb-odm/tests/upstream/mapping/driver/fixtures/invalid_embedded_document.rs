//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/InvalidEmbeddedDocument.php

use crate::php::*;

const INVALID_EMBEDDED_DOCUMENT: &str = "TestDocuments\\InvalidEmbeddedDocument";

/// The classes of the file.
pub fn declare() {
    class(INVALID_EMBEDDED_DOCUMENT)
        .property(typed_property("id", "string"))
        .declare();
}

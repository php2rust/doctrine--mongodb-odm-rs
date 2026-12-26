//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/EmbeddedDocument.php

use crate::php::*;

const EMBEDDED_DOCUMENT: &str = "TestDocuments\\EmbeddedDocument";

/// The classes of the file.
pub fn declare() {
    class(EMBEDDED_DOCUMENT)
        .property(property("name"))
        .declare();
}

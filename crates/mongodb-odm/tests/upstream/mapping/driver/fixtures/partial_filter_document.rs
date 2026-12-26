//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/PartialFilterDocument.php

use crate::php::*;

const PARTIAL_FILTER_DOCUMENT: &str = "TestDocuments\\PartialFilterDocument";

/// The classes of the file.
pub fn declare() {
    class(PARTIAL_FILTER_DOCUMENT)
        .property(property("id").protected())
        .declare();
}

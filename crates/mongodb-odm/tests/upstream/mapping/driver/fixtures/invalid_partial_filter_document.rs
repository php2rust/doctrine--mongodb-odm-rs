//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/InvalidPartialFilterDocument.php

use crate::php::*;

const INVALID_PARTIAL_FILTER_DOCUMENT: &str = "TestDocuments\\InvalidPartialFilterDocument";

/// The classes of the file.
pub fn declare() {
    class(INVALID_PARTIAL_FILTER_DOCUMENT)
        .property(property("id").protected())
        .declare();
}

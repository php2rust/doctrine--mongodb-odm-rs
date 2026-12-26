//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/WildcardIndexDocument.php

use crate::php::*;

const WILDCARD_INDEX_DOCUMENT: &str = "TestDocuments\\WildcardIndexDocument";

/// The classes of the file.
pub fn declare() {
    class(WILDCARD_INDEX_DOCUMENT)
        .property(property("id").protected())
        .declare();
}

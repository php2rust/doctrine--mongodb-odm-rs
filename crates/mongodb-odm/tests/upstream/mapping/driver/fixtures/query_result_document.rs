//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/QueryResultDocument.php

use crate::php::*;

const QUERY_RESULT_DOCUMENT: &str = "TestDocuments\\QueryResultDocument";

/// The classes of the file.
pub fn declare() {
    class(QUERY_RESULT_DOCUMENT)
        .property(property("name"))
        .property(property("count"))
        .declare();
}

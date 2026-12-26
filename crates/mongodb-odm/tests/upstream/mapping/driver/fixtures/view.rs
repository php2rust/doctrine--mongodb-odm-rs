//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/View.php

use crate::php::*;

const VIEW: &str = "TestDocuments\\View";

/// The classes of the file.
pub fn declare() {
    class(VIEW)
        .property(property("name"))
        .property(property("count"))
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/AlsoLoadDocument.php

use crate::php::*;

const ALSO_LOAD_DOCUMENT: &str = "TestDocuments\\AlsoLoadDocument";
const DATE_TIME: &str = "DateTime";

/// The classes of the file.
pub fn declare() {
    class(ALSO_LOAD_DOCUMENT)
        .property(property("id").protected())
        .property(property("createdAt").protected())
        .method("__construct", |this, _| {
            this.set("createdAt", new(DATE_TIME, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .declare();
}

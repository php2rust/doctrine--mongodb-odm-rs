//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/NotAnnotatedDocument.php

use crate::php::*;

const NOT_ANNOTATED_DOCUMENT: &str = "Documents\\Functional\\NotAnnotatedDocument";

/// The classes of the file.
pub fn declare() {
    class(NOT_ANNOTATED_DOCUMENT)
        .attribute("Document", named! { collection: "functional_tests" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("field").attribute("Field", named! {}))
        .property(property("transientField"))
        .declare();
}

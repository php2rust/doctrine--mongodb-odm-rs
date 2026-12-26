//! Upstream: doctrine/mongodb-odm tests/Documents/CustomRepository/Document.php

use crate::php::*;

const DOCUMENT: &str = "Documents\\CustomRepository\\Document";

/// The classes of the file.
pub fn declare() {
    class(DOCUMENT)
        .attribute(
            "Document",
            named! { repositoryClass: "Documents\\CustomRepository\\Repository" },
        )
        .property(property("id").protected().attribute("Id", named! {}))
        .declare();
}

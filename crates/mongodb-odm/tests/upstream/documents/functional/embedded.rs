//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Embedded.php

use crate::php::*;

const EMBEDDED: &str = "Documents\\Functional\\Embedded";

/// The classes of the file.
pub fn declare() {
    class(EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

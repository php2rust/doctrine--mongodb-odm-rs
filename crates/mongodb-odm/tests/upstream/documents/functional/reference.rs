//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Reference.php

use crate::php::*;

const REFERENCE: &str = "Documents\\Functional\\Reference";

/// The classes of the file.
pub fn declare() {
    class(REFERENCE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

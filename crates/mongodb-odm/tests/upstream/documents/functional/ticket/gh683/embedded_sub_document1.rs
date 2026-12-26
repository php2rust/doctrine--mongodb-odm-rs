//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Ticket/GH683/EmbeddedSubDocument1.php

use crate::php::*;

const EMBEDDED_SUB_DOCUMENT1: &str = "Documents\\Functional\\Ticket\\GH683\\EmbeddedSubDocument1";
const ABSTRACT_EMBEDDED: &str = "Documents\\Functional\\Ticket\\GH683\\AbstractEmbedded";

/// The classes of the file.
pub fn declare() {
    class(EMBEDDED_SUB_DOCUMENT1)
        .extends(ABSTRACT_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

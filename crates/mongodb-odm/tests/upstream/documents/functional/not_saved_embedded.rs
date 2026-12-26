//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/NotSavedEmbedded.php

use crate::php::*;

const NOT_SAVED_EMBEDDED: &str = "Documents\\Functional\\NotSavedEmbedded";

/// The classes of the file.
pub fn declare() {
    class(NOT_SAVED_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("notSaved").attribute("Field", named! { notSaved: true }))
        .declare();
}

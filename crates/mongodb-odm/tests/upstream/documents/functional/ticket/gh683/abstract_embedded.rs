//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Ticket/GH683/AbstractEmbedded.php

use crate::php::*;

const ABSTRACT_EMBEDDED: &str = "Documents\\Functional\\Ticket\\GH683\\AbstractEmbedded";
const EMBEDDED_SUB_DOCUMENT1: &str = "Documents\\Functional\\Ticket\\GH683\\EmbeddedSubDocument1";
const EMBEDDED_SUB_DOCUMENT2: &str = "Documents\\Functional\\Ticket\\GH683\\EmbeddedSubDocument2";

/// The classes of the file.
pub fn declare() {
    class(ABSTRACT_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute("DiscriminatorMap", named! { value: array! { "e1" => EMBEDDED_SUB_DOCUMENT1, "e2" => EMBEDDED_SUB_DOCUMENT2 } })
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .declare();
}

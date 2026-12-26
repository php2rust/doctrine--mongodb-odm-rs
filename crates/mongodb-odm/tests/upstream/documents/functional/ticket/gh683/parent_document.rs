//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Ticket/GH683/ParentDocument.php

use crate::php::*;

const PARENT_DOCUMENT: &str = "Documents\\Functional\\Ticket\\GH683\\ParentDocument";
const ABSTRACT_EMBEDDED: &str = "Documents\\Functional\\Ticket\\GH683\\AbstractEmbedded";

/// The classes of the file.
pub fn declare() {
    class(PARENT_DOCUMENT)
        .attribute("Document", named! { collection: "gh683_test" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("embedOne")
                .attribute("EmbedOne", named! { targetDocument: ABSTRACT_EMBEDDED }),
        )
        .property(
            property("embedMany")
                .attribute("EmbedMany", named! { targetDocument: ABSTRACT_EMBEDDED }),
        )
        .declare();
}

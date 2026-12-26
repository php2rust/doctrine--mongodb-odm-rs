//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/EmbedNamed.php

use crate::php::*;

const EMBED_NAMED: &str = "Documents\\Functional\\EmbedNamed";
const EMBEDDED_WHICH_REFERENCES: &str = "Documents\\Functional\\EmbeddedWhichReferences";

/// The classes of the file.
pub fn declare() {
    class(EMBED_NAMED)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embeddedDoc").attribute(
            "EmbedOne",
            named! { targetDocument: EMBEDDED_WHICH_REFERENCES, name: "embedded_doc" },
        ))
        .property(property("embeddedDocs").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: EMBEDDED_WHICH_REFERENCES, name: "embedded_docs" },
        ))
        .declare();
}

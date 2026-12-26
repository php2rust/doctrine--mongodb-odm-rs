//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/SimpleEmbedAndReference.php

use crate::php::*;

const SIMPLE_EMBED_AND_REFERENCE: &str = "Documents\\Functional\\SimpleEmbedAndReference";
const EMBEDDED: &str = "Documents\\Functional\\Embedded";
const REFERENCE: &str = "Documents\\Functional\\Reference";

/// The classes of the file.
pub fn declare() {
    class(SIMPLE_EMBED_AND_REFERENCE)
        .attribute("Document", named! { collection: "functional_tests" })
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("embedMany")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: EMBEDDED }),
        )
        .property(
            property("referenceMany")
                .default(array![])
                .attribute("ReferenceMany", named! { targetDocument: REFERENCE }),
        )
        .property(property("embedOne").attribute("EmbedOne", named! { targetDocument: EMBEDDED }))
        .property(
            property("referenceOne")
                .attribute("ReferenceOne", named! { targetDocument: REFERENCE }),
        )
        .declare();
}

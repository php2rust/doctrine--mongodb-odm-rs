//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/NotSaved.php

use crate::php::*;

const NOT_SAVED: &str = "Documents\\Functional\\NotSaved";
const NOT_SAVED_EMBEDDED: &str = "Documents\\Functional\\NotSavedEmbedded";

/// The classes of the file.
pub fn declare() {
    class(NOT_SAVED)
        .attribute("Document", named! { collection: "functional_tests" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("notSaved").attribute("Field", named! { notSaved: true }))
        .property(
            property("embedded")
                .attribute("EmbedOne", named! { targetDocument: NOT_SAVED_EMBEDDED }),
        )
        .declare();
}

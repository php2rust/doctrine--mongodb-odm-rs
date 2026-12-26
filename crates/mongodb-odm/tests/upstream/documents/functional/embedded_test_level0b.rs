//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/EmbeddedTestLevel0b.php

use crate::php::*;

const EMBEDDED_TEST_LEVEL0B: &str = "Documents\\Functional\\EmbeddedTestLevel0b";
const EMBEDDED_TEST_LEVEL1: &str = "Documents\\Functional\\EmbeddedTestLevel1";

/// The classes of the file.
pub fn declare() {
    class(EMBEDDED_TEST_LEVEL0B)
        .attribute("Document", named! { collection: "embedded_test" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("oneLevel1")
                .attribute("EmbedOne", named! { targetDocument: EMBEDDED_TEST_LEVEL1 }),
        )
        .property(
            property("level1")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: EMBEDDED_TEST_LEVEL1 }),
        )
        .declare();
}

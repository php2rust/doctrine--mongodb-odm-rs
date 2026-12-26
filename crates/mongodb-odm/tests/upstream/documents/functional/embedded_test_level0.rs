//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/EmbeddedTestLevel0.php

use crate::php::*;

const EMBEDDED_TEST_LEVEL0: &str = "Documents\\Functional\\EmbeddedTestLevel0";
const EMBEDDED_TEST_LEVEL1: &str = "Documents\\Functional\\EmbeddedTestLevel1";

/// The classes of the file.
pub fn declare() {
    class(EMBEDDED_TEST_LEVEL0)
        .attribute("Document", named! { collection: "embedded_test" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("level1")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: EMBEDDED_TEST_LEVEL1 }),
        )
        .declare();
}

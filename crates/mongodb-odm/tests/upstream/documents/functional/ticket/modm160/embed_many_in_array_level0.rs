//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Ticket/MODM160/EmbedManyInArrayLevel0.php

use crate::php::*;

const EMBED_MANY_IN_ARRAY_LEVEL0: &str =
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayLevel0";
const EMBED_MANY_IN_ARRAY_LEVEL1: &str =
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayLevel1";

/// The classes of the file.
pub fn declare() {
    class(EMBED_MANY_IN_ARRAY_LEVEL0)
        .attribute("Document", named! { collection: "embedded_test" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("level1").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: EMBED_MANY_IN_ARRAY_LEVEL1 },
        ))
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Ticket/MODM160/EmbedOneLevel0.php

use crate::php::*;

const EMBED_ONE_LEVEL0: &str = "Documents\\Functional\\Ticket\\MODM160\\EmbedOneLevel0";
const EMBED_ONE_LEVEL1: &str = "Documents\\Functional\\Ticket\\MODM160\\EmbedOneLevel1";

/// The classes of the file.
pub fn declare() {
    class(EMBED_ONE_LEVEL0)
        .attribute("Document", named! { collection: "embedded_test" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("level1").attribute("EmbedOne", named! { targetDocument: EMBED_ONE_LEVEL1 }),
        )
        .declare();
}

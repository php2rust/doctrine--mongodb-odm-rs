//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Ticket/MODM160/EmbedOneLevel1.php

use crate::php::*;

const EMBED_ONE_LEVEL1: &str = "Documents\\Functional\\Ticket\\MODM160\\EmbedOneLevel1";
const MODM160_LEVEL2: &str = "Documents\\Functional\\Ticket\\MODM160\\MODM160Level2";

/// The classes of the file.
pub fn declare() {
    class(EMBED_ONE_LEVEL1)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("level2").attribute("EmbedOne", named! { targetDocument: MODM160_LEVEL2 }),
        )
        .declare();
}

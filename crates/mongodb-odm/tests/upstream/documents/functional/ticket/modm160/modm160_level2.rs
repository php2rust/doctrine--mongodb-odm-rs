//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Ticket/MODM160/MODM160Level2.php

use crate::php::*;

const MODM160_LEVEL2: &str = "Documents\\Functional\\Ticket\\MODM160\\MODM160Level2";

/// The classes of the file.
pub fn declare() {
    class(MODM160_LEVEL2)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

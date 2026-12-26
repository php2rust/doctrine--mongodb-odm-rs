//! Upstream: doctrine/mongodb-odm tests/Documents/Card.php

use crate::php::*;

const CARD: &str = "Documents\\Card";
const SUIT: &str = "Documents\\Suit";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document
    class(CARD)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("suit", "Documents\\Suit").attribute("Field", named! {}))
        .property(typed_property("suitInt", "?Documents\\SuitInt").attribute("Field", named! {}))
        .property(
            typed_property("nullableSuit", "?Documents\\Suit").attribute(
                "Field",
                named! { r#type: "string", enumType: SUIT, nullable: true },
            ),
        )
        .property(typed_property("suits", "array").attribute("Field", named! { enumType: SUIT }))
        .property(typed_property("suitNonBacked", "?Documents\\SuitNonBacked"))
        .declare();
}

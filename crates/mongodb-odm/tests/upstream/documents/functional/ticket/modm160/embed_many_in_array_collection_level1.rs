//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Ticket/MODM160/EmbedManyInArrayCollectionLevel1.php

use crate::php::*;

const EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL1: &str =
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayCollectionLevel1";
const MODM160_LEVEL2: &str = "Documents\\Functional\\Ticket\\MODM160\\MODM160Level2";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL1)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("level2").attribute("EmbedMany", named! { targetDocument: MODM160_LEVEL2 }),
        )
        .method("__construct", |this, _| {
            this.set("level2", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/Ticket/MODM160/EmbedManyInArrayCollectionLevel0.php

use crate::php::*;

const EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL0: &str =
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayCollectionLevel0";
const EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL1: &str =
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayCollectionLevel1";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL0)
        .attribute("Document", named! { collection: "embedded_test" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("level1").attribute(
            "EmbedMany",
            named! { targetDocument: EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL1 },
        ))
        .method("__construct", |this, _| {
            this.set("level1", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}

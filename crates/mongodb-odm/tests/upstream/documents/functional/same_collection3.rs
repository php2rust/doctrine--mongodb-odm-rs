//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/SameCollection3.php

use crate::php::*;

const SAME_COLLECTION3: &str = "Documents\\Functional\\SameCollection3";

/// The classes of the file.
pub fn declare() {
    // Sample document without discriminator field to test defaultDiscriminatorValue
    class(SAME_COLLECTION3)
        .attribute("Document", named! { collection: "same_collection" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("test").attribute("Field", named! { r#type: "string" }))
        .declare();
}

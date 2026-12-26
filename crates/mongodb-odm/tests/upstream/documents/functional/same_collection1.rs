//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/SameCollection1.php

use crate::php::*;

const SAME_COLLECTION1: &str = "Documents\\Functional\\SameCollection1";

/// The classes of the file.
pub fn declare() {
    class(SAME_COLLECTION1)
        .attribute("Document", named! { collection: "same_collection" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute("DiscriminatorMap", named! { value: array! { "test1" => "Documents\\Functional\\SameCollection1", "test2" => "Documents\\Functional\\SameCollection2" } })
        .attribute("DefaultDiscriminatorValue", named! { value: "test1" })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("test")
            .attribute("Field", named! { r#type: "string" }))
        .declare();
}

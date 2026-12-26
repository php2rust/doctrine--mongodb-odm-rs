//! Upstream: doctrine/mongodb-odm tests/Documents/Sharded/ShardedOne.php

use crate::php::*;

const SHARDED_ONE: &str = "Documents\\Sharded\\ShardedOne";
const SHARDED_USER: &str = "Documents\\Sharded\\ShardedUser";

/// The classes of the file.
pub fn declare() {
    class(SHARDED_ONE)
        .attribute("Document", named! { collection: "sharded.one" })
        .attribute("ShardKey", named! { keys: array! { "k" => "asc" } })
        .attribute("Index", named! { keys: array! { "k" => "asc" } })
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("title")
                .default("test")
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("key")
                .default("testing")
                .attribute("Field", named! { name: "k", r#type: "string" }),
        )
        .property(
            property("user").attribute("ReferenceOne", named! { targetDocument: SHARDED_USER }),
        )
        .declare();
}

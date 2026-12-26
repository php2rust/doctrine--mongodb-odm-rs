//! Upstream: doctrine/mongodb-odm tests/Documents/Sharded/ShardedOneWithDifferentKey.php

use crate::php::*;

const SHARDED_ONE_WITH_DIFFERENT_KEY: &str = "Documents\\Sharded\\ShardedOneWithDifferentKey";

/// The classes of the file.
pub fn declare() {
    // Note: this document intentially collides with ShardedOne to test shard key changes
    class(SHARDED_ONE_WITH_DIFFERENT_KEY)
        .attribute("Document", named! { collection: "sharded.one" })
        .attribute("ShardKey", named! { keys: array! { "v" => "asc" } })
        .attribute("Index", named! { keys: array! { "v" => "asc" } })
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
            property("value")
                .default("testing")
                .attribute("Field", named! { name: "v", r#type: "string" }),
        )
        .declare();
}

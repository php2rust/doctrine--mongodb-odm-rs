//! Upstream: doctrine/mongodb-odm tests/Documents/Sharded/ShardedUser.php

use crate::php::*;

const SHARDED_USER: &str = "Documents\\Sharded\\ShardedUser";

/// The classes of the file.
pub fn declare() {
    class(SHARDED_USER)
        .attribute("Document", named! { collection: "sharded.users" })
        .attribute("ShardKey", named! { keys: array! { "_id" => "hashed" } })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

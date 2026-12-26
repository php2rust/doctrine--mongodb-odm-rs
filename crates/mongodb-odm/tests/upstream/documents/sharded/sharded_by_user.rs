//! Upstream: doctrine/mongodb-odm tests/Documents/Sharded/ShardedByUser.php

use crate::php::*;

const SHARDED_BY_USER: &str = "Documents\\Sharded\\ShardedByUser";

/// The classes of the file.
pub fn declare() {
    class(SHARDED_BY_USER)
        .attribute("Document", named! { collection: "sharded.users" })
        .attribute("ShardKey", named! { keys: array! { "user" => "asc" } })
        .property(property("id").attribute("Id", named! {}))
        .property(property("user").attribute(
            "ReferenceOne",
            named! { targetDocument: "Documents\\Sharded\\ShardedUser", name: "db_user" },
        ))
        .declare();
}

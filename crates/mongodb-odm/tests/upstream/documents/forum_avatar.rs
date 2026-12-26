//! Upstream: doctrine/mongodb-odm tests/Documents/ForumAvatar.php

use crate::php::*;

const FORUM_AVATAR: &str = "Documents\\ForumAvatar";

/// The classes of the file.
pub fn declare() {
    class(FORUM_AVATAR)
        .attribute("Document", named! {})
        .property(typed_property("id", "?string").attribute("Id", named! {}))
        .property(
            typed_property("url", "?string")
                .default(Value::Null)
                .attribute("Field", named! {}),
        )
        .declare();
}

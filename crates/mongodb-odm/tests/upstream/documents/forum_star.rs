//! Upstream: doctrine/mongodb-odm tests/Documents/ForumStar.php

use crate::php::*;

const FORUM_STAR: &str = "Documents\\ForumStar";

/// The classes of the file.
pub fn declare() {
    // Special entity that only has the $id field.
    class(FORUM_STAR)
        .attribute("Document", named! {})
        .property(typed_property("id", "?string").attribute("Id", named! {}))
        .declare();
}

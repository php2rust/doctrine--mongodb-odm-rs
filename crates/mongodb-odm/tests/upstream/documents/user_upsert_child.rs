//! Upstream: doctrine/mongodb-odm tests/Documents/UserUpsertChild.php

use crate::php::*;

const USER_UPSERT_CHILD: &str = "Documents\\UserUpsertChild";
const USER_UPSERT: &str = "Documents\\UserUpsert";

/// The classes of the file.
pub fn declare() {
    class(USER_UPSERT_CHILD)
        .extends(USER_UPSERT)
        .attribute("Document", named! { collection: "users_upsert" })
        .declare();
}

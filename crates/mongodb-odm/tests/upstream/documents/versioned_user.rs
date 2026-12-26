//! Upstream: doctrine/mongodb-odm tests/Documents/VersionedUser.php

use crate::php::*;

const VERSIONED_USER: &str = "Documents\\VersionedUser";
const USER: &str = "Documents\\User";

/// The classes of the file.
pub fn declare() {
    class(VERSIONED_USER)
        .extends(USER)
        .attribute("Document", named! { collection: "users" })
        .property(
            property("version")
                .protected()
                .attribute("Field", named! { r#type: "int" })
                .attribute("Version", named! {}),
        )
        .method("getVersion", |this, _| this.get("version"))
        .method("setVersion", |this, a| {
            let version = param(a, 0);
            this.set("version", &version)?;
            Ok(Value::Null)
        })
        .declare();
}

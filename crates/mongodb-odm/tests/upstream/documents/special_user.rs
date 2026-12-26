//! Upstream: doctrine/mongodb-odm tests/Documents/SpecialUser.php

use crate::php::*;

const SPECIAL_USER: &str = "Documents\\SpecialUser";
const USER: &str = "Documents\\User";

/// The classes of the file.
pub fn declare() {
    class(SPECIAL_USER)
        .extends(USER)
        .attribute("Document", named! {})
        .property(
            property("rules")
                .private()
                .default(array![])
                .attribute("Field", named! { r#type: "collection" }),
        )
        .method("setRules", |this, a| {
            let rules = param(a, 0);
            this.set("rules", &rules)?;
            Ok(Value::Null)
        })
        .method("getRules", |this, _| this.get("rules"))
        .declare();
}

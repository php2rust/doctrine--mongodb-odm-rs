//! Upstream: doctrine/mongodb-odm tests/Documentation/LookupRelations/User.php

use crate::php::*;

const USER: &str = "Documentation\\LookupRelations\\User";

/// The classes of the file.
pub fn declare() {
    class(USER)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("name", "string").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;

            Ok(Value::Null)
        })
        .declare();
}

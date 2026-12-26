//! Upstream: doctrine/mongodb-odm tests/Documentation/LookupRelations/Item.php

use crate::php::*;

const ITEM: &str = "Documentation\\LookupRelations\\Item";

/// The classes of the file.
pub fn declare() {
    class(ITEM)
        .attribute("Document", named! {})
        .property(
            typed_property("id", "?string")
                .default(Value::Null)
                .attribute("Id", named! {}),
        )
        .property(typed_property("name", "?string").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;

            Ok(Value::Null)
        })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Issue.php

use crate::php::*;

const ISSUE: &str = "Documents\\Issue";

/// The classes of the file.
pub fn declare() {
    class(ISSUE)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("description")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let description = param(a, 1);
            this.set("name", &name)?;
            this.set("description", &description)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("getDescription", |this, _| this.get("description"))
        .declare();
}

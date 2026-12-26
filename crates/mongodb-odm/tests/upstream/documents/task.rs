//! Upstream: doctrine/mongodb-odm tests/Documents/Task.php

use crate::php::*;

const TASK: &str = "Documents\\Task";

/// The classes of the file.
pub fn declare() {
    class(TASK)
        .attribute("Document", named! { collection: "tasks" })
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .declare();
}

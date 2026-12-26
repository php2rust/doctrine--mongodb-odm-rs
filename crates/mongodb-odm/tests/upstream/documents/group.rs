//! Upstream: doctrine/mongodb-odm tests/Documents/Group.php

use crate::php::*;

const GROUP: &str = "Documents\\Group";

/// The classes of the file.
pub fn declare() {
    class(GROUP)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(property("name").private().attribute("Field", named! {}))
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

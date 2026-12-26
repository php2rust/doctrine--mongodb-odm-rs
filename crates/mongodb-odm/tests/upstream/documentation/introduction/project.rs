//! Upstream: doctrine/mongodb-odm tests/Documentation/Introduction/Project.php

use crate::php::*;

const PROJECT: &str = "Documentation\\Introduction\\Project";

/// The classes of the file.
pub fn declare() {
    class(PROJECT)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;

            Ok(Value::Null)
        })
        .declare();
}

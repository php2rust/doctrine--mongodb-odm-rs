//! Upstream: doctrine/mongodb-odm tests/Documents/Page.php

use crate::php::*;

const PAGE: &str = "Documents\\Page";

/// The classes of the file.
pub fn declare() {
    class(PAGE)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("number").attribute("Field", named! { r#type: "int" }))
        .method("__construct", |this, a| {
            let number = param(a, 0);
            this.set("number", &number)?;
            Ok(Value::Null)
        })
        .declare();
}

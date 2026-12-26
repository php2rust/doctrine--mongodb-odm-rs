//! Upstream: doctrine/mongodb-odm tests/Documents/TypedEmbeddedDocument.php

use crate::php::*;

const TYPED_EMBEDDED_DOCUMENT: &str = "Documents\\TypedEmbeddedDocument";

/// The classes of the file.
pub fn declare() {
    class(TYPED_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(
            typed_property("name", "string")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            typed_property("number", "int")
                .private()
                .attribute("Field", named! { r#type: "int" }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let number = param(a, 1);
            this.set("name", &name)?;
            this.set("number", &number)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("getNumber", |this, _| this.get("number"))
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Feature.php

use crate::php::*;

const FEATURE: &str = "Documents\\Feature";
const PRODUCT: &str = "Documents\\Product";

/// The classes of the file.
pub fn declare() {
    class(FEATURE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("product").attribute(
            "ReferenceOne",
            named! { targetDocument: PRODUCT, inversedBy: "features", cascade: array!["all"] },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

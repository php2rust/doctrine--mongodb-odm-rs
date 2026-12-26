//! Upstream: doctrine/mongodb-odm tests/Documents/Bars/Location.php

use crate::php::*;

const LOCATION: &str = "Documents\\Bars\\Location";

/// The classes of the file.
pub fn declare() {
    class(LOCATION)
        .attribute("EmbeddedDocument", named! {})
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
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .declare();
}

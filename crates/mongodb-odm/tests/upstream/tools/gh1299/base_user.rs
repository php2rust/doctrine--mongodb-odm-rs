//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/GH1299/BaseUser.php

use crate::php::*;

const BASE_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\GH1299\\BaseUser";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document
    class(BASE_USER)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

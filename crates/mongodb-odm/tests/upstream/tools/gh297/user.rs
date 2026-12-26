//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/GH297/User.php

use crate::php::*;

const USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\GH297\\User";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document
    class(USER)
        .attribute("Document", named! {})
        .property(
            property("address")
                .private()
                .attribute("EmbedOne", named! {}),
        )
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("getAddress", |this, _| this.get("address"))
        .method("setAddress", |this, a| {
            let address = param(a, 0);
            this.set("address", &address)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

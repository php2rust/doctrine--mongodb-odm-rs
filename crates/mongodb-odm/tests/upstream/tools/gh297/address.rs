//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/GH297/Address.php

use crate::php::*;

const ADDRESS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\GH297\\Address";

/// The classes of the file.
pub fn declare() {
    // @ODM\EmbeddedDocument
    class(ADDRESS)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("street")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("getStreet", |this, _| this.get("street"))
        .method("setStreet", |this, a| {
            let street = param(a, 0);
            this.set("street", &street)?;
            Ok(Value::Null)
        })
        .declare();
}

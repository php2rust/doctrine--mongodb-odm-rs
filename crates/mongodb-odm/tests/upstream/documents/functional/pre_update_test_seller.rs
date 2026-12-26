//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/PreUpdateTestSeller.php

use crate::php::*;

const PRE_UPDATE_TEST_SELLER: &str = "Documents\\Functional\\PreUpdateTestSeller";

/// The classes of the file.
pub fn declare() {
    class(PRE_UPDATE_TEST_SELLER)
        .attribute("Document", named! { collection: "pre_update_test_seller" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("preUpdate", |_, _| Ok(Value::Null))
        .method_attribute("preUpdate", "PreUpdate", named! {})
        .declare();
}

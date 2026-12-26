//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/PreUpdateTestProduct.php

use crate::php::*;

const PRE_UPDATE_TEST_PRODUCT: &str = "Documents\\Functional\\PreUpdateTestProduct";
const PRE_UPDATE_TEST_SELLABLE: &str = "Documents\\Functional\\PreUpdateTestSellable";

/// The classes of the file.
pub fn declare() {
    class(PRE_UPDATE_TEST_PRODUCT)
        .attribute("Document", named! { collection: "pre_update_test_product" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("sellable").attribute(
            "EmbedOne",
            named! { targetDocument: PRE_UPDATE_TEST_SELLABLE },
        ))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

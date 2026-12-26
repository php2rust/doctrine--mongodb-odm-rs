//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/PreUpdateTestSellable.php

use crate::php::*;

const PRE_UPDATE_TEST_SELLABLE: &str = "Documents\\Functional\\PreUpdateTestSellable";
const PRE_UPDATE_TEST_PRODUCT: &str = "Documents\\Functional\\PreUpdateTestProduct";
const PRE_UPDATE_TEST_SELLER: &str = "Documents\\Functional\\PreUpdateTestSeller";

/// The classes of the file.
pub fn declare() {
    class(PRE_UPDATE_TEST_SELLABLE)
        .attribute("EmbeddedDocument", named! {})
        .property(property("product").attribute(
            "ReferenceOne",
            named! { targetDocument: PRE_UPDATE_TEST_PRODUCT },
        ))
        .property(property("seller").attribute(
            "ReferenceOne",
            named! { targetDocument: PRE_UPDATE_TEST_SELLER },
        ))
        .method("getProduct", |this, _| this.get("product"))
        .method("getSeller", |this, _| this.get("seller"))
        .declare();
}

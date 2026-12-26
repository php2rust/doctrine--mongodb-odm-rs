//! Upstream: doctrine/mongodb-odm tests/Documents/Ecommerce/Order.php

use crate::php::*;

const ORDER: &str = "Documents\\Ecommerce\\Order";
const CONFIGURABLE_PRODUCT: &str = "Documents\\Ecommerce\\ConfigurableProduct";

/// The classes of the file.
pub fn declare() {
    class(ORDER)
        .attribute("Document", named! {})
        .property(property("id").protected()
            .attribute("Id", named! {}))
        .property(property("products").protected().default(array![])
            .attribute("ReferenceMany", named! { targetDocument: CONFIGURABLE_PRODUCT, strategy: "addToSet", storeEmptyArray: true }))
        .method("getId", |this, _| {
        this.get("id")
    })
        .method("getProducts", |this, _| {
        this.get("products")
    })
        .declare();
}

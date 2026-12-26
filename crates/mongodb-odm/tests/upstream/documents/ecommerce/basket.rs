//! Upstream: doctrine/mongodb-odm tests/Documents/Ecommerce/Basket.php

use crate::php::*;

const BASKET: &str = "Documents\\Ecommerce\\Basket";
const CONFIGURABLE_PRODUCT: &str = "Documents\\Ecommerce\\ConfigurableProduct";

/// The classes of the file.
pub fn declare() {
    class(BASKET)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("products")
                .protected()
                .default(array![])
                .attribute(
                    "ReferenceMany",
                    named! { targetDocument: CONFIGURABLE_PRODUCT },
                ),
        )
        .method("getId", |this, _| this.get("id"))
        .method("getProducts", |this, _| this.get("products"))
        .declare();
}

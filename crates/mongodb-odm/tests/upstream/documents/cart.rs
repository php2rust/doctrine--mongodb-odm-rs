//! Upstream: doctrine/mongodb-odm tests/Documents/Cart.php

use crate::php::*;

const CART: &str = "Documents\\Cart";
const CUSTOMER: &str = "Documents\\Customer";

/// The classes of the file.
pub fn declare() {
    class(CART)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("numItems")
                .default(0)
                .attribute("Field", named! { r#type: "int" }),
        )
        .property(property("customer").attribute(
            "ReferenceOne",
            named! { targetDocument: CUSTOMER, inversedBy: "cart" },
        ))
        .declare();
}

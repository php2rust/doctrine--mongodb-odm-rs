//! Upstream: doctrine/mongodb-odm tests/Documents/Customer.php

use crate::php::*;

const CUSTOMER: &str = "Documents\\Customer";
const CART: &str = "Documents\\Cart";

/// The classes of the file.
pub fn declare() {
    class(CUSTOMER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("cartTest").attribute("Field", named! { name: "cartTest", r#type: "string" }),
        )
        .property(property("cart").attribute(
            "ReferenceOne",
            named! { targetDocument: CART, mappedBy: "customer" },
        ))
        .declare();
}

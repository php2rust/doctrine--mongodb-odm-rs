//! Upstream: doctrine/mongodb-odm tests/Documentation/BlendingOrm/Order.php

use crate::php::*;

const ORDER: &str = "Documentation\\BlendingOrm\\Order";

/// The classes of the file.
pub fn declare() {
    class(ORDER)
        .property(typed_property("id", "int"))
        .property(typed_property("productId", "string").private())
        .property(typed_property("product", "Documentation\\BlendingOrm\\Product").private())
        .method("getProductId", |this, _| this.get("productId"))
        .method("setProduct", |this, a| {
            let product = param(a, 0);
            this.set("productId", product.get("id")?)?;
            this.set("product", &product)?;
            Ok(Value::Null)
        })
        .method("getProduct", |this, _| this.get("product"))
        .declare();
}

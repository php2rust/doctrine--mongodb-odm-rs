//! Upstream: doctrine/mongodb-odm tests/Documentation/Validation/Customer.php

use crate::php::*;

const CUSTOMER: &str = "Documentation\\Validation\\Customer";

/// The classes of the file.
pub fn declare() {
    class(CUSTOMER)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("orderLimit", "float").attribute("Field", named! {}))
        .method("__construct", |this, a| {
            let order_limit = param(a, 0);
            this.set("orderLimit", &order_limit)?;

            Ok(Value::Null)
        })
        .declare();
}

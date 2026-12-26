//! Upstream: doctrine/mongodb-odm tests/Documentation/Validation/OrderLine.php

use crate::php::*;

const ORDER_LINE: &str = "Documentation\\Validation\\OrderLine";

/// The classes of the file.
pub fn declare() {
    class(ORDER_LINE)
        .attribute("EmbeddedDocument", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("amount", "float").attribute("Field", named! {}))
        .method("__construct", |this, a| {
            let amount = param(a, 0);
            this.set("amount", &amount)?;

            Ok(Value::Null)
        })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documentation/Introduction/Address.php

use crate::php::*;

const ADDRESS: &str = "Documentation\\Introduction\\Address";

/// The classes of the file.
pub fn declare() {
    class(ADDRESS)
        .attribute("EmbeddedDocument", named! {})
        .property(typed_property("address", "string").attribute("Field", named! {}))
        .property(typed_property("city", "string").attribute("Field", named! {}))
        .property(typed_property("state", "string").attribute("Field", named! {}))
        .property(typed_property("zipcode", "string").attribute("Field", named! {}))
        .method("__construct", |this, a| {
            let address = param(a, 0);
            let city = param(a, 1);
            let state = param(a, 2);
            let zipcode = param(a, 3);
            this.set("address", &address)?;
            this.set("city", &city)?;
            this.set("state", &state)?;
            this.set("zipcode", &zipcode)?;

            Ok(Value::Null)
        })
        .declare();
}

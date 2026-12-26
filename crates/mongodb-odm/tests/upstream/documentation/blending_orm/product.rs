//! Upstream: doctrine/mongodb-odm tests/Documentation/BlendingOrm/Product.php

use crate::php::*;

const PRODUCT: &str = "Documentation\\BlendingOrm\\Product";

/// The classes of the file.
pub fn declare() {
    class(PRODUCT)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("title", "string").attribute("Field", named! {}))
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documentation/ResolveTargetDocument/CustomerModule/Customer.php

use crate::php::*;

const CUSTOMER: &str = "Documentation\\ResolveTargetDocument\\CustomerModule\\Customer";

/// The classes of the file.
pub fn declare() {
    class(CUSTOMER)
        .is_abstract()
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .declare();
}

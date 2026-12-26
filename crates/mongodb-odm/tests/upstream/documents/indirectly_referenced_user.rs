//! Upstream: doctrine/mongodb-odm tests/Documents/IndirectlyReferencedUser.php

use crate::php::*;

const INDIRECTLY_REFERENCED_USER: &str = "Documents\\IndirectlyReferencedUser";
const USER: &str = "Documents\\User";

/// The classes of the file.
pub fn declare() {
    class(INDIRECTLY_REFERENCED_USER)
        .attribute("EmbeddedDocument", named! {})
        .property(property("user").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, storeAs: "ref" },
        ))
        .declare();
}

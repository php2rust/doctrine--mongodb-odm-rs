//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/NullFieldValues.php

use crate::php::*;

const NULL_FIELD_VALUES: &str = "Documents\\Functional\\NullFieldValues";

/// The classes of the file.
pub fn declare() {
    class(NULL_FIELD_VALUES)
        .attribute("Document", named! { collection: "functional_tests" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("field").attribute("Field", named! { nullable: true }))
        .declare();
}

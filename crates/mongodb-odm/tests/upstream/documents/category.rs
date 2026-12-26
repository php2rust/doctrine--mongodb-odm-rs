//! Upstream: doctrine/mongodb-odm tests/Documents/Category.php

use crate::php::*;

const CATEGORY: &str = "Documents\\Category";
const BASE_CATEGORY: &str = "Documents\\BaseCategory";

/// The classes of the file.
pub fn declare() {
    class(CATEGORY)
        .extends(BASE_CATEGORY)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
}

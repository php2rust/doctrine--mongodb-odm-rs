//! Upstream: doctrine/mongodb-odm tests/Documents/SubCategory.php

use crate::php::*;

const SUB_CATEGORY: &str = "Documents\\SubCategory";
const BASE_CATEGORY: &str = "Documents\\BaseCategory";

/// The classes of the file.
pub fn declare() {
    class(SUB_CATEGORY)
        .extends(BASE_CATEGORY)
        .attribute("EmbeddedDocument", named! {})
        .declare();
}

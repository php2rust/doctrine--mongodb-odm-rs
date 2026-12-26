//! Upstream: doctrine/mongodb-odm tests/Documents/OtherSubProject.php

use crate::php::*;

const OTHER_SUB_PROJECT: &str = "Documents\\OtherSubProject";
const PROJECT: &str = "Documents\\Project";

/// The classes of the file.
pub fn declare() {
    class(OTHER_SUB_PROJECT)
        .extends(PROJECT)
        .attribute("Document", named! {})
        .declare();
}

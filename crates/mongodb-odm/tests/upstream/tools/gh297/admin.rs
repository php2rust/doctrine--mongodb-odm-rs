//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/GH297/Admin.php

use crate::php::*;

const ADMIN: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\GH297\\Admin";
const USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\GH297\\User";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document
    class(ADMIN)
        .extends(USER)
        .attribute("Document", named! {})
        .declare();
}

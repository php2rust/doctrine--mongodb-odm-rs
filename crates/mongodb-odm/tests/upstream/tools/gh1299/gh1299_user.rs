//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/GH1299/GH1299User.php

use crate::php::*;

const GH1299_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\GH1299\\GH1299User";
const BASE_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\GH1299\\BaseUser";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document
    class(GH1299_USER)
        .extends(BASE_USER)
        .attribute("Document", named! {})
        .property(
            property("lastname")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
}

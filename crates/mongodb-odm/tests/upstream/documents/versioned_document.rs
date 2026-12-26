//! Upstream: doctrine/mongodb-odm tests/Documents/VersionedDocument.php

use crate::php::*;

const VERSIONED_DOCUMENT: &str = "Documents\\VersionedDocument";
const BASE_DOCUMENT: &str = "Documents\\BaseDocument";

/// The classes of the file.
pub fn declare() {
    // Documents\VersionedDocument
    class(VERSIONED_DOCUMENT)
        .extends(BASE_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("version")
                .attribute("Version", named! {})
                .attribute("Field", named! { r#type: "int" }),
        )
        .declare();
}

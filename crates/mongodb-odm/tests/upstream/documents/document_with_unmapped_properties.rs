//! Upstream: doctrine/mongodb-odm tests/Documents/DocumentWithUnmappedProperties.php

use crate::php::*;

const DOCUMENT_WITH_UNMAPPED_PROPERTIES: &str = "Documents\\DocumentWithUnmappedProperties";

/// The classes of the file.
pub fn declare() {
    class(DOCUMENT_WITH_UNMAPPED_PROPERTIES)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("foo", "string").default("bar"))
        .property(typed_property("mappedField", "string").attribute("Field", named! {}))
        .declare();
}

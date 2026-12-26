//! Upstream: doctrine/mongodb-odm tests/Documents/DocumentWithStaticProperty.php

use crate::php::*;

const DOCUMENT_WITH_STATIC_PROPERTY: &str = "Documents\\DocumentWithStaticProperty";

/// The classes of the file.
pub fn declare() {
    class(DOCUMENT_WITH_STATIC_PROPERTY)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .static_property("foo", "bar")
        .property(typed_property("mappedField", "string").attribute("Field", named! {}))
        .declare();
}

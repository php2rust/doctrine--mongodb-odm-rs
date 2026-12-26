//! Upstream: doctrine/mongodb-odm tests/Documents/UserTyped.php

use crate::php::*;

const USER_TYPED: &str = "Documents\\UserTyped";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document()
    class(USER_TYPED)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("username", "string").attribute("Field", named! {}))
        .property(typed_property("dateTime", "DateTime").attribute("Field", named! {}))
        .property(
            typed_property("dateTimeImmutable", "DateTimeImmutable").attribute("Field", named! {}),
        )
        .property(typed_property("array", "array").attribute("Field", named! {}))
        .property(typed_property("boolean", "bool").attribute("Field", named! {}))
        .property(typed_property("float", "float").attribute("Field", named! {}))
        .property(typed_property("int", "int").attribute("Field", named! {}))
        .property(
            typed_property("embedMany", "Documents\\CustomCollection")
                .attribute("EmbedMany", named! {}),
        )
        .property(
            typed_property("referenceMany", "Documents\\CustomCollection")
                .attribute("ReferenceMany", named! {}),
        )
        .declare();
}

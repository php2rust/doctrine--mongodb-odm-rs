//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/fixtures/NullableFieldsDocument.php

use crate::php::*;

const NULLABLE_FIELDS_DOCUMENT: &str = "TestDocuments\\NullableFieldsDocument";

/// The classes of the file.
pub fn declare() {
    class(NULLABLE_FIELDS_DOCUMENT)
        .property(property("id").protected())
        .property(property("username").protected())
        .property(property("address").protected())
        .property(property("profile").protected())
        .property(property("phonenumbers").protected())
        .property(property("groups").protected())
        .declare();
}

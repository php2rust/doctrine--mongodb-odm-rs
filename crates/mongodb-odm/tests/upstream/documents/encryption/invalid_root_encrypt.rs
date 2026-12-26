//! Upstream: doctrine/mongodb-odm tests/Documents/Encryption/InvalidRootEncrypt.php

use crate::php::*;

const INVALID_ROOT_ENCRYPT: &str = "Documents\\Encryption\\InvalidRootEncrypt";

/// The classes of the file.
pub fn declare() {
    // Root document cannot be encrypted.
    class(INVALID_ROOT_ENCRYPT)
        .attribute("Document", named! {})
        .attribute("Encrypt", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .declare();
}

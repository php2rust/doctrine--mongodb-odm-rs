//! Upstream: doctrine/mongodb-odm tests/Documents/Encryption/Contact.php

use crate::php::*;

const CONTACT: &str = "Documents\\Encryption\\Contact";

/// The classes of the file.
pub fn declare() {
    class(CONTACT)
        .attribute("EmbeddedDocument", named! {})
        .property(
            typed_property("email", "string")
                .attribute("Field", named! {})
                .attribute("Encrypt", named! {}),
        )
        .property(
            typed_property("phone", "string")
                .attribute("Field", named! {})
                .attribute("Encrypt", named! {}),
        )
        .method("__construct", |this, a| {
            let email = param(a, 0);
            let phone = param(a, 1);
            this.set("email", &email)?;
            this.set("phone", &phone)?;

            Ok(Value::Null)
        })
        .declare();
}

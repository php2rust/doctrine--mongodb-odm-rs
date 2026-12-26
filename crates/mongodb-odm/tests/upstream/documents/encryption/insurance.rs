//! Upstream: doctrine/mongodb-odm tests/Documents/Encryption/Insurance.php

use crate::php::*;

const INSURANCE: &str = "Documents\\Encryption\\Insurance";

/// The classes of the file.
pub fn declare() {
    class(INSURANCE)
        .attribute("EmbeddedDocument", named! {})
        .property(
            typed_property("provider", "string")
                .attribute("Field", named! {})
                .attribute("Encrypt", named! {}),
        )
        .property(
            typed_property("policyNumber", "string")
                .attribute("Field", named! {})
                .attribute("Encrypt", named! {}),
        )
        .method("__construct", |this, a| {
            let provider = param(a, 0);
            let policy_number = param(a, 1);
            this.set("provider", &provider)?;
            this.set("policyNumber", &policy_number)?;

            Ok(Value::Null)
        })
        .declare();
}

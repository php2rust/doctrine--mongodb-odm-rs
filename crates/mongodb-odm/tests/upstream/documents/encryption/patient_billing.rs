//! Upstream: doctrine/mongodb-odm tests/Documents/Encryption/PatientBilling.php

use crate::php::*;

const PATIENT_BILLING: &str = "Documents\\Encryption\\PatientBilling";

/// The classes of the file.
pub fn declare() {
    class(PATIENT_BILLING)
        .attribute("EmbeddedDocument", named! {})
        .property(typed_property("type", "string").attribute("Field", named! {}))
        .property(typed_property("number", "string").attribute("Field", named! {}))
        .method("__construct", |this, a| {
            let type_value = param(a, 0);
            let number = param(a, 1);
            this.set("type", &type_value)?;
            this.set("number", &number)?;

            Ok(Value::Null)
        })
        .declare();
}

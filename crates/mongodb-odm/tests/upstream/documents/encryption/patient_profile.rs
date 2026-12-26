//! Upstream: doctrine/mongodb-odm tests/Documents/Encryption/PatientProfile.php

use crate::php::*;

const PATIENT_PROFILE: &str = "Documents\\Encryption\\PatientProfile";
const INSURANCE: &str = "Documents\\Encryption\\Insurance";
const CONTACT: &str = "Documents\\Encryption\\Contact";

/// The classes of the file.
pub fn declare() {
    class(PATIENT_PROFILE)
        .attribute("Document", named! { collection: "patient_profile" })
        .property(typed_property("id", "?string").attribute("Id", named! {}))
        .property(
            typed_property("nationalId", "string")
                .attribute("Field", named! {})
                .attribute("Encrypt", named! {}),
        )
        .property(
            typed_property("insurance", "Documents\\Encryption\\Insurance")
                .attribute("EmbedOne", named! { targetDocument: INSURANCE }),
        )
        .property(
            typed_property("contact", "Documents\\Encryption\\Contact")
                .attribute("EmbedOne", named! { targetDocument: CONTACT }),
        )
        .property(
            typed_property("emergencyContact", "Documents\\Encryption\\Contact")
                .attribute("EmbedOne", named! { targetDocument: CONTACT }),
        )
        .method("__construct", |this, a| {
            let national_id = param(a, 0);
            let insurance = param(a, 1);
            let contact = param(a, 2);
            let emergency_contact = param(a, 3);
            this.set("nationalId", &national_id)?;
            this.set("insurance", &insurance)?;
            this.set("contact", &contact)?;
            this.set("emergencyContact", &emergency_contact)?;

            Ok(Value::Null)
        })
        .declare();
}

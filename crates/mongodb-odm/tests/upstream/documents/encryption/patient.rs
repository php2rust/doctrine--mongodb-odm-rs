//! Upstream: doctrine/mongodb-odm tests/Documents/Encryption/Patient.php

use crate::php::*;

const PATIENT: &str = "Documents\\Encryption\\Patient";
const PATIENT_RECORD: &str = "Documents\\Encryption\\PatientRecord";

/// The classes of the file.
pub fn declare() {
    class(PATIENT)
        .attribute("Document", named! { collection: "patients" })
        .property(typed_property("id", "?string").attribute("Id", named! {}))
        .property(typed_property("patientName", "string").attribute("Field", named! {}))
        .property(typed_property("patientId", "int").attribute("Field", named! {}))
        .property(
            typed_property("patientRecord", "Documents\\Encryption\\PatientRecord")
                .attribute("EmbedOne", named! { targetDocument: PATIENT_RECORD }),
        )
        .method("__construct", |this, a| {
            let patient_name = param(a, 0);
            let patient_id = param(a, 1);
            let patient_record = param(a, 2);
            this.set("patientName", &patient_name)?;
            this.set("patientId", &patient_id)?;
            this.set("patientRecord", &patient_record)?;

            Ok(Value::Null)
        })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Encryption/PatientRecord.php

use crate::php::*;

const PATIENT_RECORD: &str = "Documents\\Encryption\\PatientRecord";
const ENCRYPT_QUERY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\EncryptQuery";
const PATIENT_BILLING: &str = "Documents\\Encryption\\PatientBilling";

/// The classes of the file.
pub fn declare() {
    class(PATIENT_RECORD)
        .attribute("EmbeddedDocument", named! {})
        .property(typed_property("id", "?string")
            .attribute("Id", named! {}))
        .property(typed_property("ssn", "string")
            .attribute("Field", named! {})
            .attribute("Encrypt", named! { queryType: enum_case(ENCRYPT_QUERY, "Equality") }))
        .property(typed_property("billing", "Documents\\Encryption\\PatientBilling")
            .attribute("EmbedOne", named! { targetDocument: PATIENT_BILLING })
            .attribute("Encrypt", named! {}))
        .property(typed_property("billingAmount", "int")
            .attribute("Field", named! {})
            .attribute("Encrypt", named! { queryType: enum_case(ENCRYPT_QUERY, "Range"), sparsity: 1, trimFactor: 4, min: 100, max: 2000 }))
        .method("__construct", |this, a| {
        let ssn = param(a, 0);
        let billing = param(a, 1);
        let billing_amount = param(a, 2);
        this.set("ssn", &ssn)?;
        this.set("billing", &billing)?;
        this.set("billingAmount", &billing_amount)?;

        Ok(Value::Null)
    })
        .declare();
}

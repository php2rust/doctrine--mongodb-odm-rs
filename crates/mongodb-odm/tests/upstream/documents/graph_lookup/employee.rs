//! Upstream: doctrine/mongodb-odm tests/Documents/GraphLookup/Employee.php

use crate::php::*;

const EMPLOYEE: &str = "Documents\\GraphLookup\\Employee";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(EMPLOYEE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("reportsTo").attribute(
            "ReferenceOne",
            named! { targetDocument: EMPLOYEE, cascade: array!["persist"], storeAs: "ref" },
        ))
        .property(property("reportsToId").attribute(
            "ReferenceOne",
            named! { targetDocument: EMPLOYEE, cascade: array!["persist"], storeAs: "id" },
        ))
        .property(property("reportingEmployees").attribute(
            "ReferenceMany",
            named! { targetDocument: EMPLOYEE, mappedBy: "reportsTo" },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let mut reports_to = param(a, 1);
            this.set("name", &name)?;
            this.set("reportsTo", &reports_to)?;
            this.set("reportsToId", &reports_to)?;
            this.set("reportingEmployees", new(ARRAY_COLLECTION, &[])?)?;

            if !reports_to.is_truthy() {
                return Ok(Value::Null);
            }

            reports_to.write(&[property_step("reportingEmployees"), Step::Push], &this)?;
            Ok(Value::Null)
        })
        .declare();
}

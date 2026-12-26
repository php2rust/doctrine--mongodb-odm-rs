//! Upstream: doctrine/mongodb-odm tests/Documents/GraphLookup/ReportingHierarchy.php

use crate::php::*;

const REPORTING_HIERARCHY: &str = "Documents\\GraphLookup\\ReportingHierarchy";
const EMPLOYEE: &str = "Documents\\GraphLookup\\Employee";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(REPORTING_HIERARCHY)
        .attribute("QueryResultDocument", named! {})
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
        .property(
            property("reportingHierarchy")
                .attribute("EmbedMany", named! { targetDocument: EMPLOYEE }),
        )
        .method("__construct", |this, _| {
            this.set("reportingHierarchy", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/GraphLookup/Airport.php

use crate::php::*;

const AIRPORT: &str = "Documents\\GraphLookup\\Airport";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(AIRPORT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("code").attribute("Field", named! { r#type: "string" }))
        .property(property("connections").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: AIRPORT, cascade: array!["persist"], storeAs: "ref" },
        ))
        .property(property("connectionIds").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: AIRPORT, cascade: array!["persist"], storeAs: "id" },
        ))
        .method("__construct", |this, a| {
            let code = param(a, 0);
            this.set("code", &code)?;
            this.set("connections", new(ARRAY_COLLECTION, &[])?)?;
            this.set("connectionIds", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("addConnection", |this, a| {
            let airport = param(a, 0);
            if this
                .get("connections")?
                .call("contains", args![airport])?
                .is_truthy()
            {
                return Ok(Value::Null);
            }

            this.get("connections")?.call("add", args![airport])?;
            this.get("connectionIds")?.call("add", args![airport])?;
            airport.call("addConnection", args![this])?;
            Ok(Value::Null)
        })
        .declare();
}

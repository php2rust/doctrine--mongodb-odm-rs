//! Upstream: doctrine/mongodb-odm tests/Documents/GraphLookup/Traveller.php

use crate::php::*;

const TRAVELLER: &str = "Documents\\GraphLookup\\Traveller";
const AIRPORT: &str = "Documents\\GraphLookup\\Airport";

/// The classes of the file.
pub fn declare() {
    class(TRAVELLER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("nearestAirport").attribute(
            "ReferenceOne",
            named! { targetDocument: AIRPORT, cascade: array!["persist"], storeAs: "ref" },
        ))
        .property(property("nearestAirportId").attribute(
            "ReferenceOne",
            named! { targetDocument: AIRPORT, cascade: array!["persist"], storeAs: "id" },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let nearest_airport = param(a, 1);
            this.set("name", &name)?;
            this.set("nearestAirport", &nearest_airport)?;
            this.set("nearestAirportId", &nearest_airport)?;
            Ok(Value::Null)
        })
        .declare();
}

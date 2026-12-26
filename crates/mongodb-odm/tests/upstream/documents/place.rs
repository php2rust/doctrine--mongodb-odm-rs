//! Upstream: doctrine/mongodb-odm tests/Documents/Place.php

use crate::php::*;

const PLACE: &str = "Documents\\Place";

/// The classes of the file.
pub fn declare() {
    // For testing $geoNear and other geographic operators
    class(PLACE)
        .attribute("Document", named! { collection: "places" })
        .attribute(
            "Index",
            named! { keys: array! { "location" => "2dsphere" } },
        )
        .property(typed_property("id", "?string").attribute("Id", named! {}))
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .property(typed_property("location", "array").attribute("Field", named! {}))
        .property(typed_property("category", "string").attribute("Field", named! {}))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let location = param(a, 1);
            let category = param(a, 2);
            this.set("name", &name)?;
            this.set("location", &location)?;
            this.set("category", &category)?;

            Ok(Value::Null)
        })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Bars/Bar.php

use crate::php::*;

const BAR: &str = "Documents\\Bars\\Bar";
const LOCATION: &str = "Documents\\Bars\\Location";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(BAR)
        .attribute("Document", named! { collection: "bars" })
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("locations")
                .private()
                .attribute("EmbedMany", named! { targetDocument: LOCATION }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("locations", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("addLocation", |this, a| {
            let location = param(a, 0);
            this.clone()
                .write(&[property_step("locations"), Step::Push], &location)?;
            Ok(Value::Null)
        })
        .method("getLocations", |this, _| this.get("locations"))
        .method("setLocations", |this, a| {
            let locations = param(a, 0);
            this.set("locations", &locations)?;
            Ok(Value::Null)
        })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Address.php

use crate::php::*;

const ADDRESS: &str = "Documents\\Address";

/// The classes of the file.
pub fn declare() {
    class(ADDRESS)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("address")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("city")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("state")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("zipcode")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("count")
                .default(0)
                .attribute("Field", named! { r#type: "int", strategy: "increment" }),
        )
        .property(
            property("subAddress")
                .private()
                .attribute("EmbedOne", named! { targetDocument: ADDRESS }),
        )
        .property(
            property("test")
                .private()
                .attribute("Field", named! { name: "testFieldName", r#type: "string" }),
        )
        .method("setSubAddress", |this, a| {
            let sub_address = param(a, 0);
            this.set("subAddress", &sub_address)?;
            Ok(Value::Null)
        })
        .method("getSubAddress", |this, _| this.get("subAddress"))
        .method("getAddress", |this, _| this.get("address"))
        .method("setAddress", |this, a| {
            let address = param(a, 0);
            this.set("address", &address)?;
            Ok(Value::Null)
        })
        .method("getCity", |this, _| this.get("city"))
        .method("setCity", |this, a| {
            let city = param(a, 0);
            this.set("city", &city)?;
            Ok(Value::Null)
        })
        .method("getState", |this, _| this.get("state"))
        .method("setState", |this, a| {
            let state = param(a, 0);
            this.set("state", &state)?;
            Ok(Value::Null)
        })
        .method("getZipcode", |this, _| this.get("zipcode"))
        .method("setZipcode", |this, a| {
            let zipcode = param(a, 0);
            this.set("zipcode", &zipcode)?;
            Ok(Value::Null)
        })
        .declare();
}

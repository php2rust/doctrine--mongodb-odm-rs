//! Upstream: doctrine/mongodb-odm tests/Documents/CmsAddress.php

use crate::php::*;

const CMS_ADDRESS: &str = "Documents\\CmsAddress";
const CMS_USER: &str = "Documents\\CmsUser";

/// The classes of the file.
pub fn declare() {
    class(CMS_ADDRESS)
        .attribute(
            "Index",
            named! { keys: array! { "country" => "asc", "zip" => "asc", "city" => "asc" } },
        )
        .attribute("SearchIndex", named! { dynamic: true })
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("country").attribute("Field", named! { r#type: "string" }))
        .property(property("zip").attribute("Field", named! { r#type: "string" }))
        .property(property("city").attribute("Field", named! { r#type: "string" }))
        .property(property("user").attribute("ReferenceOne", named! { targetDocument: CMS_USER }))
        .method("getId", |this, _| this.get("id"))
        .method("getUser", |this, _| this.get("user"))
        .method("getCountry", |this, _| this.get("country"))
        .method("getZipCode", |this, _| this.get("zip"))
        .method("getCity", |this, _| this.get("city"))
        .method("setUser", |this, a| {
            let user = param(a, 0);
            if identical(this.get("user")?, &user) {
                return Ok(Value::Null);
            }

            this.set("user", &user)?;
            user.call("setAddress", args![this])?;
            Ok(Value::Null)
        })
        .declare();
}

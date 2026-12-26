//! Upstream: doctrine/mongodb-odm tests/Documents/CmsPhonenumber.php

use crate::php::*;

const CMS_PHONENUMBER: &str = "Documents\\CmsPhonenumber";
const CMS_USER: &str = "Documents\\CmsUser";

/// The classes of the file.
pub fn declare() {
    class(CMS_PHONENUMBER)
        .attribute("Document", named! {})
        .property(
            property("phonenumber")
                .attribute("Id", named! { strategy: "NONE", r#type: "custom_id" }),
        )
        .property(property("user").attribute(
            "ReferenceOne",
            named! { targetDocument: CMS_USER, cascade: array!["merge"] },
        ))
        .method("setUser", |this, a| {
            let user = param(a, 0);
            this.set("user", &user)?;
            Ok(Value::Null)
        })
        .method("getUser", |this, _| this.get("user"))
        .declare();
}

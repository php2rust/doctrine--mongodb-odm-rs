//! Upstream: doctrine/mongodb-odm tests/Documents/CmsGroup.php

use crate::php::*;

const CMS_GROUP: &str = "Documents\\CmsGroup";
const CMS_USER: &str = "Documents\\CmsUser";

/// The classes of the file.
pub fn declare() {
    class(CMS_GROUP)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("users").attribute("ReferenceMany", named! { targetDocument: CMS_USER }))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("addUser", |this, a| {
            let user = param(a, 0);
            this.clone()
                .write(&[property_step("users"), Step::Push], &user)?;
            Ok(Value::Null)
        })
        .method("getUsers", |this, _| this.get("users"))
        .declare();
}

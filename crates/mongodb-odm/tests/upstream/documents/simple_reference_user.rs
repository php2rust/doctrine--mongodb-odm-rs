//! Upstream: doctrine/mongodb-odm tests/Documents/SimpleReferenceUser.php

use crate::php::*;

const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
const USER: &str = "Documents\\User";

/// The classes of the file.
pub fn declare() {
    class(SIMPLE_REFERENCE_USER)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("user")
            .attribute("ReferenceOne", named! { targetDocument: USER, storeAs: "id", name: "userId", inversedBy: "simpleReferenceManyInverse" })
            .attribute("Index", named! {}))
        .property(property("users").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: USER, storeAs: "id" }))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .method("setUser", |this, a| {
        let user = param(a, 0);
        this.set("user", &user)?;
        Ok(Value::Null)
    })
        .method("getUser", |this, _| {
        this.get("user")
    })
        .method("addUser", |this, a| {
        let user = param(a, 0);
        this.clone().write(&[property_step("users"), Step::Push], &user)?;
        Ok(Value::Null)
    })
        .method("getUsers", |this, _| {
        this.get("users")
    })
        .method("setName", |this, a| {
        let name = param(a, 0);
        this.set("name", &name)?;
        Ok(Value::Null)
    })
        .method("getName", |this, _| {
        this.get("name")
    })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/CustomUser.php

use crate::php::*;

const CUSTOM_USER: &str = "Documents\\CustomUser";
const ACCOUNT: &str = "Documents\\Account";

/// The classes of the file.
pub fn declare() {
    class(CUSTOM_USER)
        .attribute("Document", named! { collection: "custom_users" })
        .property(
            property("id")
                .protected()
                .attribute("Id", named! { strategy: "none" }),
        )
        .property(
            property("username")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("password")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("account").protected().attribute(
            "ReferenceOne",
            named! { targetDocument: ACCOUNT, cascade: array!["all"] },
        ))
        .method("getId", |this, _| this.get("id"))
        .method("setId", |this, a| {
            let id = param(a, 0);
            this.set("id", &id)?;
            Ok(Value::Null)
        })
        .method("setUsername", |this, a| {
            let username = param(a, 0);
            this.set("username", &username)?;
            Ok(Value::Null)
        })
        .method("getUsername", |this, _| this.get("username"))
        .method("setPassword", |this, a| {
            let password = param(a, 0);
            this.set("password", &password)?;
            Ok(Value::Null)
        })
        .method("getPassword", |this, _| this.get("password"))
        .method("setAccount", |this, a| {
            let account = param(a, 0);
            this.set("account", &account)?;
            this.get("account")?.call("setUser", args![this])?;
            Ok(Value::Null)
        })
        .method("getAccount", |this, _| this.get("account"))
        .declare();
}

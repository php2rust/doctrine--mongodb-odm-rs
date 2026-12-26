//! Upstream: doctrine/mongodb-odm tests/Documents/Event.php

use crate::php::*;

const EVENT: &str = "Documents\\Event";
const USER: &str = "Documents\\User";

/// The classes of the file.
pub fn declare() {
    class(EVENT)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("user")
                .private()
                .attribute("ReferenceOne", named! { targetDocument: USER }),
        )
        .property(
            property("title")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("type")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("setUser", |this, a| {
            let user = param(a, 0);
            this.set("user", &user)?;
            Ok(Value::Null)
        })
        .method("getUser", |this, _| this.get("user"))
        .method("getTitle", |this, _| this.get("title"))
        .method("setTitle", |this, a| {
            let title = param(a, 0);
            this.set("title", &title)?;
            Ok(Value::Null)
        })
        .method("getType", |this, _| this.get("type"))
        .method("setType", |this, a| {
            let type_value = param(a, 0);
            this.set("type", &type_value)?;
            Ok(Value::Null)
        })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Phonenumber.php

use crate::php::*;

const PHONENUMBER: &str = "Documents\\Phonenumber";
const USER: &str = "Documents\\User";

/// The classes of the file.
pub fn declare() {
    class(PHONENUMBER)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("phonenumber")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("lastCalledBy").private().attribute(
            "ReferenceOne",
            named! { targetDocument: USER, cascade: array!["persist"] },
        ))
        .method("__construct", |this, a| {
            let phonenumber = param(a, 0);
            let last_called_by = param(a, 1);
            this.set("phonenumber", &phonenumber)?;
            this.set("lastCalledBy", &last_called_by)?;
            Ok(Value::Null)
        })
        .method("getPhonenumber", |this, _| this.get("phonenumber"))
        .method("setPhonenumber", |this, a| {
            let phonenumber = param(a, 0);
            this.set("phonenumber", &phonenumber)?;
            Ok(Value::Null)
        })
        .method("getLastCalledBy", |this, _| this.get("lastCalledBy"))
        .method("setLastCalledBy", |this, a| {
            let last_called_by = param(a, 0);
            this.set("lastCalledBy", &last_called_by)?;
            Ok(Value::Null)
        })
        .declare();
}

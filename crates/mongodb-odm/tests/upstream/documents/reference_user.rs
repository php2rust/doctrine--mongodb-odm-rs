//! Upstream: doctrine/mongodb-odm tests/Documents/ReferenceUser.php

use crate::php::*;

const REFERENCE_USER: &str = "Documents\\ReferenceUser";
const USER: &str = "Documents\\User";
const INDIRECTLY_REFERENCED_USER: &str = "Documents\\IndirectlyReferencedUser";

/// The classes of the file.
pub fn declare() {
    // A document to test the different "storeAs" values
    class(REFERENCE_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("user").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, storeAs: "id" },
        ))
        .property(property("users").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: USER, storeAs: "id" },
        ))
        .property(property("parentUser").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, storeAs: "dbRef" },
        ))
        .property(property("parentUsers").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: USER, storeAs: "dbRef" },
        ))
        .property(property("otherUser").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, storeAs: "dbRefWithDb" },
        ))
        .property(property("otherUsers").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: USER, storeAs: "dbRefWithDb" },
        ))
        .property(property("referencedUser").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, storeAs: "ref" },
        ))
        .property(property("referencedUsers").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: USER, storeAs: "ref" },
        ))
        .property(
            property("indirectlyReferencedUsers")
                .default(array![])
                .attribute(
                    "EmbedMany",
                    named! { targetDocument: INDIRECTLY_REFERENCED_USER },
                ),
        )
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("setUser", |this, a| {
            let user = param(a, 0);
            this.set("user", &user)?;
            Ok(Value::Null)
        })
        .method("getUser", |this, _| this.get("user"))
        .method("addUser", |this, a| {
            let user = param(a, 0);
            this.clone()
                .write(&[property_step("users"), Step::Push], &user)?;
            Ok(Value::Null)
        })
        .method("getUsers", |this, _| this.get("users"))
        .method("setParentUser", |this, a| {
            let parent_user = param(a, 0);
            this.set("parentUser", &parent_user)?;
            Ok(Value::Null)
        })
        .method("getParentUser", |this, _| this.get("parentUser"))
        .method("addParentUser", |this, a| {
            let parent_user = param(a, 0);
            this.clone()
                .write(&[property_step("parentUsers"), Step::Push], &parent_user)?;
            Ok(Value::Null)
        })
        .method("getParentUsers", |this, _| this.get("parentUsers"))
        .method("setOtherUser", |this, a| {
            let other_user = param(a, 0);
            this.set("otherUser", &other_user)?;
            Ok(Value::Null)
        })
        .method("getOtherUser", |this, _| this.get("otherUser"))
        .method("addOtherUser", |this, a| {
            let other_user = param(a, 0);
            this.clone()
                .write(&[property_step("otherUsers"), Step::Push], &other_user)?;
            Ok(Value::Null)
        })
        .method("getOtherUsers", |this, _| this.get("otherUsers"))
        .method("setReferencedUser", |this, a| {
            let referenced_user = param(a, 0);
            this.set("referencedUser", &referenced_user)?;
            Ok(Value::Null)
        })
        .method("getreferencedUser", |this, _| this.get("referencedUser"))
        .method("addReferencedUser", |this, a| {
            let referenced_user = param(a, 0);
            this.clone().write(
                &[property_step("referencedUsers"), Step::Push],
                &referenced_user,
            )?;
            Ok(Value::Null)
        })
        .method("getReferencedUsers", |this, _| this.get("referencedUsers"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

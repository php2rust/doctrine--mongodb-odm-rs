//! Upstream: doctrine/mongodb-odm tests/Documents/ForumUser.php

use crate::php::*;

const FORUM_USER: &str = "Documents\\ForumUser";
const FORUM_AVATAR: &str = "Documents\\ForumAvatar";
const FORUM_STAR: &str = "Documents\\ForumStar";

/// The classes of the file.
pub fn declare() {
    class(FORUM_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("username").attribute("Field", named! { r#type: "string" }))
        .property(property("avatar").attribute(
            "ReferenceOne",
            named! { targetDocument: FORUM_AVATAR, cascade: array!["persist"] },
        ))
        .property(typed_property("star", "?Documents\\ForumStar").attribute(
            "ReferenceOne",
            named! { targetDocument: FORUM_STAR, cascade: array!["persist"] },
        ))
        .method("getId", |this, _| this.get("id"))
        .method("getUsername", |this, _| this.get("username"))
        .method("getAvatar", |this, _| this.get("avatar"))
        .method("setAvatar", |this, a| {
            let avatar = param(a, 0);
            this.set("avatar", &avatar)?;
            Ok(Value::Null)
        })
        .method("getStar", |this, _| this.get("star"))
        .method("setStar", |this, a| {
            let star = param(a, 0);
            this.set("star", &star)?;
            Ok(Value::Null)
        })
        .declare();
}

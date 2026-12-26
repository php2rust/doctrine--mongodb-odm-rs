//! Upstream: doctrine/mongodb-odm tests/Documents/Comment.php

use crate::php::*;

const COMMENT: &str = "Documents\\Comment";
const COMMENT_REPOSITORY: &str = "Documents\\CommentRepository";
const USER: &str = "Documents\\User";
const BLOG_POST: &str = "Documents\\BlogPost";

/// The classes of the file.
pub fn declare() {
    class(COMMENT)
        .attribute("Document", named! { repositoryClass: COMMENT_REPOSITORY })
        .property(property("id").attribute("Id", named! {}))
        .property(property("text").attribute("Field", named! { r#type: "string" }))
        .property(property("author").attribute(
            "ReferenceOne",
            named! { targetDocument: USER, cascade: array!["all"] },
        ))
        .property(property("parent").attribute(
            "ReferenceOne",
            named! { targetDocument: BLOG_POST, inversedBy: "comments", cascade: array!["all"] },
        ))
        .property(
            property("date")
                .attribute("Field", named! { r#type: "date" })
                .attribute("Index", named! { order: "1" }),
        )
        .property(
            property("isByAdmin")
                .default(false)
                .attribute("Field", named! { r#type: "bool" }),
        )
        .method("__construct", |this, a| {
            let text_value = param(a, 0);
            let date_value = param(a, 1);
            let is_by_admin = param_or(a, 2, false);
            this.set("text", &text_value)?;
            this.set("date", &date_value)?;
            this.set("isByAdmin", &is_by_admin)?;
            Ok(Value::Null)
        })
        .method("getText", |this, _| this.get("text"))
        .declare();
}

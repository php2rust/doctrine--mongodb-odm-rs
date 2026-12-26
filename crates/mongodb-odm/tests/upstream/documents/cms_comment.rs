//! Upstream: doctrine/mongodb-odm tests/Documents/CmsComment.php

use crate::php::*;

const CMS_COMMENT: &str = "Documents\\CmsComment";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";

/// The classes of the file.
pub fn declare() {
    class(CMS_COMMENT)
        .attribute("Index", named! { keys: array! { "topic" => "asc" } })
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("topic").attribute("Field", named! {}))
        .property(property("text").attribute("Field", named! {}))
        .property(
            property("article").attribute("ReferenceOne", named! { targetDocument: CMS_ARTICLE }),
        )
        .property(property("authorIp").attribute("Field", named! { name: "ip", r#type: "string" }))
        .property(
            property("nullableField")
                .attribute("Field", named! { r#type: "string", nullable: true }),
        )
        .method("setArticle", |this, a| {
            let article = param(a, 0);
            this.set("article", &article)?;
            Ok(Value::Null)
        })
        .method("__toString", |this, _| {
            Ok(format!("{}[id={}]", CMS_COMMENT, text(&this.get("id")?)).to_value())
        })
        .declare();
}

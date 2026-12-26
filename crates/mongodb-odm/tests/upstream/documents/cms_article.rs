//! Upstream: doctrine/mongodb-odm tests/Documents/CmsArticle.php

use crate::php::*;

const CMS_ARTICLE: &str = "Documents\\CmsArticle";
const CMS_USER: &str = "Documents\\CmsUser";
const CMS_COMMENT: &str = "Documents\\CmsComment";

/// The classes of the file.
pub fn declare() {
    class(CMS_ARTICLE)
        .attribute("Index", named! { keys: array! { "topic" => "asc" } })
        .attribute("SearchIndex", named! { name: "search_articles", dynamic: true, fields: array! { "title" => array! { "type" => "autocomplete" }, "text" => array! { "type" => "string" }, "not_mapped_field" => array! { "type" => "token" } } })
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("topic")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("title")
            .attribute("Field", named! { r#type: "string", name: "article_title" }))
        .property(property("text")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("user")
            .attribute("ReferenceOne", named! { targetDocument: CMS_USER }))
        .property(property("comments")
            .attribute("ReferenceMany", named! { targetDocument: CMS_COMMENT }))
        .method("setAuthor", |this, a| {
        let author = param(a, 0);
        this.set("user", &author)?;
        Ok(Value::Null)
    })
        .method("addComment", |this, a| {
        let comment = param(a, 0);
        this.clone().write(&[property_step("comments"), Step::Push], &comment)?;
        comment.call("setArticle", args![this])?;
        Ok(Value::Null)
    })
        .declare();
}

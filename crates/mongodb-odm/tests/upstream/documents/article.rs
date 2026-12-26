//! Upstream: doctrine/mongodb-odm tests/Documents/Article.php

use crate::php::*;

const ARTICLE: &str = "Documents\\Article";

/// The classes of the file.
pub fn declare() {
    class(ARTICLE)
        .attribute("Document", named! { collection: "articles" })
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("title")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("body")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("createdAt")
                .private()
                .attribute("Field", named! { r#type: "date" }),
        )
        .property(
            property("tags")
                .private()
                .default(array![])
                .attribute("Field", named! { r#type: "collection" }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("getTitle", |this, _| this.get("title"))
        .method("setTitle", |this, a| {
            let title = param(a, 0);
            this.set("title", &title)?;
            Ok(Value::Null)
        })
        .method("getBody", |this, _| this.get("body"))
        .method("setBody", |this, a| {
            let body = param(a, 0);
            this.set("body", &body)?;
            Ok(Value::Null)
        })
        .method("getCreatedAt", |this, _| this.get("createdAt"))
        .method("setCreatedAt", |this, a| {
            let created_at = param(a, 0);
            this.set("createdAt", &created_at)?;
            Ok(Value::Null)
        })
        .method("addTag", |this, a| {
            let tag = param(a, 0);
            this.clone()
                .write(&[property_step("tags"), Step::Push], &tag)?;
            Ok(Value::Null)
        })
        .method("removeTag", |this, a| {
            let tag = param(a, 0);
            if !in_array(args![tag, this.get("tags")?])?.is_truthy() {
                return Ok(Value::Null);
            }

            this.clone().unset(&[
                property_step("tags"),
                at(array_search(args![tag, this.get("tags")?])?),
            ])?;
            Ok(Value::Null)
        })
        .method("getTags", |this, _| this.get("tags"))
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/BlogPost.php

use crate::php::*;

const BLOG_POST: &str = "Documents\\BlogPost";
const TAG: &str = "Documents\\Tag";
const COMMENT: &str = "Documents\\Comment";
const USER: &str = "Documents\\User";

/// The classes of the file.
pub fn declare() {
    class(BLOG_POST)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("tags").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: TAG, inversedBy: "blogPosts", cascade: array!["all"] }))
        .property(property("comments").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: COMMENT, mappedBy: "parent", cascade: array!["all"], prime: array!["author"] }))
        .property(property("firstComment")
            .attribute("ReferenceOne", named! { targetDocument: COMMENT, mappedBy: "parent", sort: array! { "date" => "asc" } }))
        .property(property("latestComment")
            .attribute("ReferenceOne", named! { targetDocument: COMMENT, mappedBy: "parent", sort: array! { "date" => "desc" } }))
        .property(property("last5Comments").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: COMMENT, mappedBy: "parent", sort: array! { "date" => "desc" }, limit: 5 }))
        .property(property("adminComments").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: COMMENT, mappedBy: "parent", criteria: array! { "isByAdmin" => true }, sort: array! { "date" => "desc" } }))
        .property(property("repoComment")
            .attribute("ReferenceOne", named! { targetDocument: COMMENT, mappedBy: "parent", repositoryMethod: "findOneComment" }))
        .property(property("repoComments")
            .attribute("ReferenceMany", named! { targetDocument: COMMENT, mappedBy: "parent", repositoryMethod: "findManyComments" }))
        .property(property("repoCommentsWithPrimer")
            .attribute("ReferenceMany", named! { targetDocument: COMMENT, mappedBy: "parent", repositoryMethod: "findManyComments", prime: array!["author"] }))
        .property(property("repoCommentsSet")
            .attribute("ReferenceMany", named! { targetDocument: COMMENT, mappedBy: "parent", strategy: "set", repositoryMethod: "findManyComments" }))
        .property(property("repoCommentsWithoutMappedBy")
            .attribute("ReferenceMany", named! { targetDocument: COMMENT, repositoryMethod: "findManyComments" }))
        .property(property("user")
            .attribute("ReferenceOne", named! { targetDocument: USER, inversedBy: "posts", nullable: true }))
        .method("__construct", |this, a| {
        let name = param(a, 0);
        this.set("name", &name)?;
        Ok(Value::Null)
    })
        .method("getName", |this, _| {
        this.get("name")
    })
        .method("addTag", |this, a| {
        let tag = param(a, 0);
        tag.call("addBlogPost", args![this])?;

        // synchronously updating inverse side
        this.clone().write(&[property_step("tags"), Step::Push], &tag)?;
        Ok(Value::Null)
    })
        .method("addComment", |this, a| {
        let comment = param(a, 0);
        comment.set("parent", &this)?;
        this.clone().write(&[property_step("comments"), Step::Push], &comment)?;
        Ok(Value::Null)
    })
        .method("setUser", |this, a| {
        let user = param(a, 0);
        this.set("user", &user)?;
        Ok(Value::Null)
    })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Tag.php

use crate::php::*;

const TAG: &str = "Documents\\Tag";
const BLOG_POST: &str = "Documents\\BlogPost";

/// The classes of the file.
pub fn declare() {
    class(TAG)
        .attribute("Document", named! {})
        .property(typed_property("id", "?string").attribute("Id", named! {}))
        .property(typed_property("name", "string").attribute("Field", named! {}))
        .property(property("blogPosts").attribute(
            "ReferenceMany",
            named! { targetDocument: BLOG_POST, mappedBy: "tags" },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("addBlogPost", |this, a| {
            let blog_post = param(a, 0);
            this.clone()
                .write(&[property_step("blogPosts"), Step::Push], &blog_post)?;
            Ok(Value::Null)
        })
        .declare();
}

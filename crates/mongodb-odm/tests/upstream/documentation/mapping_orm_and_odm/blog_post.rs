//! Upstream: doctrine/mongodb-odm tests/Documentation/MappingOrmAndOdm/BlogPost.php

use crate::php::*;

const BLOG_POST: &str = "Documentation\\MappingOrmAndOdm\\BlogPost";
const ODM_BLOG_POST_REPOSITORY: &str = "Documentation\\MappingOrmAndOdm\\OdmBlogPostRepository";

/// The classes of the file.
pub fn declare() {
    class(BLOG_POST)
        .attribute(
            "Document",
            named! { repositoryClass: ODM_BLOG_POST_REPOSITORY },
        )
        .property(
            typed_property("id", "int")
                .attribute("Id", named! { r#type: "int", strategy: "INCREMENT" }),
        )
        .property(typed_property("title", "string").attribute("Field", named! {}))
        .property(typed_property("body", "string").attribute("Field", named! {}))
        .declare();
}

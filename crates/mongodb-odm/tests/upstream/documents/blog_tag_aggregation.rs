//! Upstream: doctrine/mongodb-odm tests/Documents/BlogTagAggregation.php

use crate::php::*;

const BLOG_TAG_AGGREGATION: &str = "Documents\\BlogTagAggregation";
const TAG: &str = "Documents\\Tag";

/// The classes of the file.
pub fn declare() {
    class(BLOG_TAG_AGGREGATION)
        .attribute("QueryResultDocument", named! {})
        .property(
            property("tag").attribute("ReferenceOne", named! { targetDocument: TAG, name: "_id" }),
        )
        .property(property("numPosts").attribute("Field", named! { r#type: "int" }))
        .declare();
}

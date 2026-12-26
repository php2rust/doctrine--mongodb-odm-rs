//! Upstream: doctrine/mongodb-odm tests/Documents/CmsPage.php

use crate::php::*;

const CMS_PAGE: &str = "Documents\\CmsPage";

/// The classes of the file.
pub fn declare() {
    class(CMS_PAGE)
        .is_abstract()
        .attribute(
            "Index",
            named! { keys: array! { "slug" => "asc" }, options: array! { "unique" => "true" } },
        )
        .attribute("MappedSuperclass", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("slug").attribute("Field", named! { r#type: "string" }))
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/CmsContent.php

use crate::php::*;

const CMS_CONTENT: &str = "Documents\\CmsContent";
const CMS_PAGE: &str = "Documents\\CmsPage";

/// The classes of the file.
pub fn declare() {
    class(CMS_CONTENT)
        .extends(CMS_PAGE)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .property(property("title").attribute("Field", named! { r#type: "string" }))
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/CmsProduct.php

use crate::php::*;

const CMS_PRODUCT: &str = "Documents\\CmsProduct";
const CMS_CONTENT: &str = "Documents\\CmsContent";

/// The classes of the file.
pub fn declare() {
    class(CMS_PRODUCT)
        .extends(CMS_CONTENT)
        .attribute("Document", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

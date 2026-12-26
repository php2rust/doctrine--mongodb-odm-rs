//! Upstream: doctrine/mongodb-odm tests/Documents/IdentifiedChapter.php

use crate::php::*;

const IDENTIFIED_CHAPTER: &str = "Documents\\IdentifiedChapter";
const PAGE: &str = "Documents\\Page";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(IDENTIFIED_CHAPTER)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("pages").attribute("EmbedMany", named! { targetDocument: PAGE }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("pages", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}

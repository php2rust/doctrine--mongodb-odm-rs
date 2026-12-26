//! Upstream: doctrine/mongodb-odm tests/Documents/Chapter.php

use crate::php::*;

const CHAPTER: &str = "Documents\\Chapter";
const PAGE: &str = "Documents\\Page";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(CHAPTER)
        .attribute("EmbeddedDocument", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("pages").attribute("EmbedMany", named! { targetDocument: PAGE }))
        .property(
            property("nbPages")
                .default(0)
                .attribute("Field", named! { r#type: "int" }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("pages", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("doThisAfterAnUpdate", |this, _| {
            // Do not do this at home, it is here only to see if nothing breaks,
            // field will not be updated in database with new value unless another
            // flush() is made.
            this.set("nbPages", this.get("pages")?.call("count", &[])?)?;
            Ok(Value::Null)
        })
        .method_attribute("doThisAfterAnUpdate", "PostUpdate", named! {})
        .declare();
}

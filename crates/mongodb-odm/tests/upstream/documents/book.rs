//! Upstream: doctrine/mongodb-odm tests/Documents/Book.php

use crate::php::*;

const BOOK: &str = "Documents\\Book";
const CHAPTER: &str = "Documents\\Chapter";
const IDENTIFIED_CHAPTER: &str = "Documents\\IdentifiedChapter";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(BOOK)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("version")
                .default(1)
                .attribute("Field", named! { r#type: "int" })
                .attribute("Version", named! {}),
        )
        .property(property("chapters").attribute(
            "EmbedMany",
            named! { targetDocument: CHAPTER, strategy: "atomicSet" },
        ))
        .property(property("identifiedChapters").attribute(
            "EmbedMany",
            named! { targetDocument: IDENTIFIED_CHAPTER, strategy: "atomicSet" },
        ))
        .method("__construct", |this, _| {
            this.set("chapters", new(ARRAY_COLLECTION, &[])?)?;
            this.set("identifiedChapters", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}

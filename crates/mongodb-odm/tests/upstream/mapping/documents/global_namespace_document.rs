//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Documents/GlobalNamespaceDocument.php

use crate::php::*;

const DOCTRINE_GLOBAL_ARTICLE: &str = "DoctrineGlobal_Article";
const DOCTRINE_GLOBAL_USER: &str = "DoctrineGlobal_User";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document
    class(DOCTRINE_GLOBAL_ARTICLE)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("headline")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("text")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("author").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: DOCTRINE_GLOBAL_USER },
        ))
        .property(property("editor").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: DOCTRINE_GLOBAL_USER },
        ))
        .declare();

    // @ODM\Document
    class(DOCTRINE_GLOBAL_USER)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("username")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("email")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/TypedDocument.php

use crate::php::*;

const TYPED_DOCUMENT: &str = "Documents\\TypedDocument";
const TYPED_EMBEDDED_DOCUMENT: &str = "Documents\\TypedEmbeddedDocument";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(TYPED_DOCUMENT)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(typed_property("name", "string").attribute("Field", named! { r#type: "string" }))
        .property(
            typed_property("embedOne", "Documents\\TypedEmbeddedDocument").attribute(
                "EmbedOne",
                named! { targetDocument: TYPED_EMBEDDED_DOCUMENT },
            ),
        )
        .property(
            typed_property("nullableEmbedOne", "?Documents\\TypedEmbeddedDocument").attribute(
                "EmbedOne",
                named! { targetDocument: TYPED_EMBEDDED_DOCUMENT, nullable: true },
            ),
        )
        .property(
            typed_property(
                "initializedNullableEmbedOne",
                "?Documents\\TypedEmbeddedDocument",
            )
            .default(Value::Null)
            .attribute(
                "EmbedOne",
                named! { targetDocument: TYPED_EMBEDDED_DOCUMENT, nullable: true },
            ),
        )
        .property(
            typed_property("referenceOne", "Documents\\TypedDocument")
                .attribute("ReferenceOne", named! { targetDocument: TYPED_DOCUMENT }),
        )
        .property(
            typed_property("nullableReferenceOne", "?Documents\\TypedDocument").attribute(
                "ReferenceOne",
                named! { targetDocument: TYPED_DOCUMENT, nullable: true },
            ),
        )
        .property(
            typed_property(
                "initializedNullableReferenceOne",
                "?Documents\\TypedDocument",
            )
            .default(Value::Null)
            .attribute(
                "ReferenceOne",
                named! { targetDocument: TYPED_DOCUMENT, nullable: true },
            ),
        )
        .property(
            typed_property("embedMany", "Doctrine\\Common\\Collections\\Collection")
                .private()
                .attribute(
                    "EmbedMany",
                    named! { targetDocument: TYPED_EMBEDDED_DOCUMENT },
                ),
        )
        .method("__construct", |this, _| {
            this.set("embedMany", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getEmbedMany", |this, _| this.get("embedMany"))
        .declare();
}

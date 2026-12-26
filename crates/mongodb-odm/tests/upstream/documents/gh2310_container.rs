//! Upstream: doctrine/mongodb-odm tests/Documents/GH2310Container.php

use crate::php::*;

const GH2310_CONTAINER: &str = "Documents\\GH2310Container";
const GH2310_EMBEDDED: &str = "Documents\\GH2310Embedded";

/// The classes of the file.
pub fn declare() {
    class(GH2310_CONTAINER)
        .attribute("Document", named! {})
        .property(typed_property("id", "?string").attribute("Id", named! {}))
        .property(
            typed_property("embedded", "?Documents\\GH2310Embedded").attribute(
                "EmbedOne",
                named! { targetDocument: GH2310_EMBEDDED, nullable: true },
            ),
        )
        .method("__construct", |this, a| {
            let id = param(a, 0);
            let embedded = param(a, 1);
            this.set("id", &id)?;
            this.set("embedded", &embedded)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH2310_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(typed_property("value", "int").attribute("Field", named! { r#type: "int" }))
        .declare();
}

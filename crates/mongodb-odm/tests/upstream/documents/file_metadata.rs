//! Upstream: doctrine/mongodb-odm tests/Documents/FileMetadata.php

use crate::php::*;

const FILE_METADATA: &str = "Documents\\FileMetadata";
const USER: &str = "Documents\\User";
const EMBEDDED: &str = "Documents\\Functional\\Embedded";

/// The classes of the file.
pub fn declare() {
    class(FILE_METADATA)
        .is_final()
        .attribute("EmbeddedDocument", named! {})
        .property(property("owner").private().attribute(
            "ReferenceOne",
            named! { targetDocument: USER, cascade: array!["persist"] },
        ))
        .property(
            property("embedOne")
                .private()
                .attribute("EmbedOne", named! { targetDocument: EMBEDDED }),
        )
        .method("__construct", |this, _| {
            this.set("embedOne", new(EMBEDDED, &[])?)?;
            Ok(Value::Null)
        })
        .method("getOwner", |this, _| this.get("owner"))
        .method("setOwner", |this, a| {
            let owner = param(a, 0);
            this.set("owner", &owner)?;
            Ok(Value::Null)
        })
        .method("getEmbedOne", |this, _| this.get("embedOne"))
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/Functional/EmbeddedWhichReferences.php

use crate::php::*;

const EMBEDDED_WHICH_REFERENCES: &str = "Documents\\Functional\\EmbeddedWhichReferences";
const REFERENCE: &str = "Documents\\Functional\\Reference";

/// The classes of the file.
pub fn declare() {
    class(EMBEDDED_WHICH_REFERENCES)
        .attribute("EmbeddedDocument", named! {})
        .property(property("referencedDoc").attribute(
            "ReferenceOne",
            named! { targetDocument: REFERENCE, name: "reference_doc" },
        ))
        .property(property("referencedDocs").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: REFERENCE, name: "reference_docs" },
        ))
        .declare();
}

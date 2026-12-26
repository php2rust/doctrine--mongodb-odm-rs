//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH467Test.php

use crate::php::*;

const GH467_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH467Document";
const PERSISTENT_COLLECTION: &str = "Doctrine\\ODM\\MongoDB\\PersistentCollection";
const GH467_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH467EmbeddedDocument";
const GH467_REFERENCED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH467ReferencedDocument";

/// The classes of the file.
pub fn declare() {
    class(GH467_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("col").attribute("Field", named! { r#type: "collection" }))
        .property(property("embedMany").attribute(
            "EmbedMany",
            named! { targetDocument: GH467_EMBEDDED_DOCUMENT },
        ))
        .property(property("refMany").attribute(
            "ReferenceMany",
            named! { targetDocument: GH467_EMBEDDED_DOCUMENT },
        ))
        .declare();
    class(GH467_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(GH467_REFERENCED_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH467Test",
    ..TestClass::BASE
};

#[test]
fn testMergeDocumentWithUnsetCollectionFields() {
    run(
        &TEST,
        "testMergeDocumentWithUnsetCollectionFields",
        |this| {
            let mut doc = new(GH467_DOCUMENT, &[])?;

            this.dm().call("persist", args![doc])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            doc = this.dm().call("merge", args![doc])?;

            assert_null(doc.get("col")?);
            assert_instance_of(PERSISTENT_COLLECTION, doc.get("embedMany")?);
            assert_empty(doc.get("embedMany")?);
            assert_instance_of(PERSISTENT_COLLECTION, doc.get("refMany")?);
            assert_empty(doc.get("refMany")?);
            Ok(())
        },
    );
}

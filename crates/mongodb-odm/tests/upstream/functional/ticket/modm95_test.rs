//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM95Test.php

use crate::php::*;

const MODM95_TEST_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM95TestEmbeddedDocument";
const MODM95_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM95TestDocument";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(MODM95_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embeddedDocuments").attribute(
            "EmbedMany",
            named! { targetDocument: MODM95_TEST_EMBEDDED_DOCUMENT },
        ))
        .method("__construct", |this, _| {
            this.set("embeddedDocuments", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("setEmbeddedDocuments", |this, a| {
            let embedded_documents = param(a, 0);
            this.get("embeddedDocuments")?.call("clear", &[])?;

            for (_, embedded_document) in embedded_documents.each()? {
                this.get("embeddedDocuments")?
                    .call("add", args![embedded_document])?;
            }
            Ok(Value::Null)
        })
        .declare();
    class(MODM95_TEST_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM95Test",
    ..TestClass::BASE
};

#[test]
fn testDocumentWithEmbeddedDocuments() {
    run(&TEST, "testDocumentWithEmbeddedDocuments", |this| {
        let embedded_documents = array![new(MODM95_TEST_EMBEDDED_DOCUMENT, args!["foo"])?];

        let mut test_doc = new(MODM95_TEST_DOCUMENT, &[])?;
        test_doc.call("setEmbeddedDocuments", args![embedded_documents])?;
        this.dm().call("persist", args![test_doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test_doc = this
            .dm()
            .call("find", args![MODM95_TEST_DOCUMENT, test_doc.get("id")?])?;

        assert_equals(
            &embedded_documents,
            test_doc.get("embeddedDocuments")?.call("toArray", &[])?,
        );

        this.dm().call("remove", args![test_doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let mut test_doc_load = this
            .dm()
            .call("find", args![MODM95_TEST_DOCUMENT, test_doc.get("id")?])?;
        assert_null(&test_doc_load);

        this.dm().call("persist", args![test_doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test_doc_load = this
            .dm()
            .call("find", args![MODM95_TEST_DOCUMENT, test_doc.get("id")?])?;
        assert_not_null(&test_doc_load);

        assert_equals(
            &embedded_documents,
            test_doc_load
                .get("embeddedDocuments")?
                .call("toArray", &[])?,
        );
        Ok(())
    });
}

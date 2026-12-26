//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH561Test.php

use crate::php::*;

const GH561_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH561EmbeddedDocument";
const GH561_ANOTHER_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH561AnotherEmbeddedDocument";
const GH561_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH561Document";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH561_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embeddedDocuments").attribute(
            "EmbedMany",
            named! { targetDocument: GH561_EMBEDDED_DOCUMENT, strategy: "set" },
        ))
        .method("__construct", |this, _| {
            this.set("embeddedDocuments", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH561_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("embeddedDocuments").attribute(
            "EmbedMany",
            named! { targetDocument: GH561_ANOTHER_EMBEDDED_DOCUMENT, strategy: "set" },
        ))
        .method("__construct", |this, _| {
            this.set("embeddedDocuments", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH561_ANOTHER_EMBEDDED_DOCUMENT)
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
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH561Test",
    ..TestClass::BASE
};

#[test]
fn testPersistMainDocument() {
    run(&TEST, "testPersistMainDocument", |this| {
        let mut embedded_document = new(GH561_EMBEDDED_DOCUMENT, &[])?;
        embedded_document.get("embeddedDocuments")?.call(
            "add",
            args![new(GH561_ANOTHER_EMBEDDED_DOCUMENT, args!["foo"])?],
        )?;

        let mut document = new(GH561_DOCUMENT, &[])?;
        document
            .get("embeddedDocuments")?
            .call("add", args![embedded_document])?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("find", args![GH561_DOCUMENT, document.get("id")?])?;
        assert_instance_of(GH561_DOCUMENT, &document);
        assert_count(1, document.get("embeddedDocuments")?);

        embedded_document = document.get("embeddedDocuments")?.call("first", &[])?;
        assert_instance_of(GH561_EMBEDDED_DOCUMENT, &embedded_document);
        assert_count(1, embedded_document.get("embeddedDocuments")?);

        let another_embedded_document = embedded_document
            .get("embeddedDocuments")?
            .call("first", &[])?;
        assert_instance_of(GH561_ANOTHER_EMBEDDED_DOCUMENT, &another_embedded_document);
        assert_equals("foo", another_embedded_document.get("name")?);
        Ok(())
    });
}

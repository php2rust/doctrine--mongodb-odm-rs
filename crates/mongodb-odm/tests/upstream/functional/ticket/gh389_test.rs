//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH389Test.php

use crate::php::*;

const ROOT_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\RootDocument";
const EMPTY_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\EmptyEmbeddedDocument";
const EMPTY_MAPPED_SUPER_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\EmptyMappedSuperClass";

/// The classes of the file.
pub fn declare() {
    class(ROOT_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("emptyEmbeddedDocument").protected().attribute(
            "EmbedOne",
            named! { targetDocument: EMPTY_MAPPED_SUPER_CLASS },
        ))
        .method("__construct", |this, _| {
            this.set("emptyEmbeddedDocument", new(EMPTY_EMBEDDED_DOCUMENT, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getEmptyEmbeddedDocument", |this, _| {
            this.get("emptyEmbeddedDocument")
        })
        .declare();
    class(EMPTY_MAPPED_SUPER_CLASS)
        .attribute("MappedSuperclass", named! {})
        .attribute("DiscriminatorField", named! { value: "foobar" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "empty" => EMPTY_EMBEDDED_DOCUMENT } },
        )
        .declare();
    class(EMPTY_EMBEDDED_DOCUMENT)
        .extends(EMPTY_MAPPED_SUPER_CLASS)
        .attribute("EmbeddedDocument", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH389Test",
    ..TestClass::BASE
};

#[test]
fn testDiscriminatorEmptyEmbeddedDocument() {
    run(&TEST, "testDiscriminatorEmptyEmbeddedDocument", |this| {
        // Create root document (with empty embedded document)
        let mut root_document = new(ROOT_DOCUMENT, &[])?;

        // Persist root document
        this.dm().call("persist", args![root_document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // Get root document id
        let root_document_id = root_document.call("getId", &[])?;
        root_document = Value::Null;

        // Get root document
        root_document = this
            .dm()
            .call("getRepository", args![ROOT_DOCUMENT])?
            .call("find", args![root_document_id])?;

        // Test
        assert_instance_of(
            EMPTY_EMBEDDED_DOCUMENT,
            root_document.call("getEmptyEmbeddedDocument", &[])?,
        );
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH566Test.php

use crate::php::*;

const GH566_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH566Document";
const GH566_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH566EmbeddedDocument";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";

/// The classes of the file.
pub fn declare() {
    class(GH566_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("version")
            .attribute("EmbedOne", named! { targetDocument: GH566_EMBEDDED_DOCUMENT }))
        .property(property("versions")
            .attribute("EmbedMany", named! { targetDocument: GH566_EMBEDDED_DOCUMENT }))
        .property(property("children")
            .attribute("ReferenceMany", named! { targetDocument: GH566_DOCUMENT, cascade: array!["all"], mappedBy: "version.parent", sort: array! { "version.sequence" => "asc" } }))
        .method("__construct", |this, _| {
        this.set("versions", new(ARRAY_COLLECTION, &[])?)?;
        this.set("children", new(ARRAY_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .declare();
    class(GH566_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("sequence").default(0)
            .attribute("Field", named! { r#type: "int" }))
        .property(property("parent")
            .attribute("ReferenceOne", named! { targetDocument: GH566_DOCUMENT, cascade: array!["all"], inversedBy: "children" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH566Test",
    ..TestClass::BASE
};

#[test]
fn testFoo() {
    run(&TEST, "testFoo", |this| {
        let class_value = GH566_DOCUMENT.to_value();

        let mut doc1 = new(GH566_DOCUMENT, &[])?;
        let mut doc2 = new(GH566_DOCUMENT, &[])?;
        let mut doc3 = new(GH566_DOCUMENT, &[])?;

        this.dm().call("persist", args![doc1])?;
        this.dm().call("persist", args![doc2])?;
        this.dm().call("persist", args![doc3])?;

        let embedded_doc1 = new(GH566_EMBEDDED_DOCUMENT, &[])?;
        embedded_doc1.set("sequence", 1)?;
        embedded_doc1.set("parent", &doc1)?;
        let embedded_doc2 = new(GH566_EMBEDDED_DOCUMENT, &[])?;
        embedded_doc2.set("sequence", 2)?;
        embedded_doc2.set("parent", &doc2)?;

        doc3.set("version", &embedded_doc2)?;
        doc3.set(
            "versions",
            new(
                ARRAY_COLLECTION,
                args![array![embedded_doc1, embedded_doc2]],
            )?,
        )?;

        this.dm().call("flush", &[])?;

        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, doc1.get("children")?);
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, doc2.get("children")?);
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, doc3.get("children")?);

        // The inverse-side $children PersistentCollection on these documents
        // is already initialized by this point, so we need to either clear the
        // DocumentManager or reset the PersistentCollections.
        doc1.get("children")?.call("setInitialized", args![false])?;
        doc2.get("children")?.call("setInitialized", args![false])?;
        doc3.get("children")?.call("setInitialized", args![false])?;

        doc1 = this
            .dm()
            .call("find", args![class_value, doc1.get("id")?])?;
        let doc1_children = iterator_to_array(args![doc1.get("children")?, false])?;

        assert_empty(&doc1_children);

        doc2 = this
            .dm()
            .call("find", args![class_value, doc2.get("id")?])?;
        let doc2_children = iterator_to_array(args![doc2.get("children")?, false])?;

        assert_count(1, &doc2_children);
        assert_same(&doc3, doc2_children.at(0)?);

        doc3 = this
            .dm()
            .call("find", args![class_value, doc3.get("id")?])?;
        let doc3_children = iterator_to_array(args![doc3.get("children")?, false])?;

        assert_empty(&doc3_children);
        Ok(())
    });
}

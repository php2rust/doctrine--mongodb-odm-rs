//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1011Test.php

use crate::php::*;

const GH1011_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1011Document";
const GH1011_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1011Embedded";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH1011_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embeds").attribute(
            "EmbedMany",
            named! { targetDocument: GH1011_EMBEDDED, strategy: "set" },
        ))
        .method("__construct", |this, _| {
            this.set("embeds", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH1011_EMBEDDED)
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
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1011Test",
    ..TestClass::BASE
};

#[test]
fn testClearCollection() {
    run(&TEST, "testClearCollection", |this| {
        let doc = new(GH1011_DOCUMENT, &[])?;
        doc.get("embeds")?
            .call("add", args![new(GH1011_EMBEDDED, args!["test1"])?])?;
        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        doc.get("embeds")?.call("clear", &[])?;
        doc.get("embeds")?
            .call("add", args![new(GH1011_EMBEDDED, args!["test2"])?])?;
        this.uow().call("computeChangeSets", &[])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, doc.get("embeds")?);
        assert_true(
            this.uow()
                .call("isCollectionScheduledForUpdate", args![doc.get("embeds")?])?,
        );
        assert_false(this.uow().call(
            "isCollectionScheduledForDeletion",
            args![doc.get("embeds")?],
        )?);
        Ok(())
    });
}

#[test]
fn testReplaceCollection() {
    run(&TEST, "testReplaceCollection", |this| {
        let doc = new(GH1011_DOCUMENT, &[])?;
        doc.get("embeds")?
            .call("add", args![new(GH1011_EMBEDDED, args!["test1"])?])?;
        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        let old_collection = doc.get("embeds")?;
        doc.set("embeds", new(ARRAY_COLLECTION, &[])?)?;
        doc.get("embeds")?
            .call("add", args![new(GH1011_EMBEDDED, args!["test2"])?])?;
        this.uow().call("computeChangeSets", &[])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, doc.get("embeds")?);
        assert_true(
            this.uow()
                .call("isCollectionScheduledForUpdate", args![doc.get("embeds")?])?,
        );
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &old_collection);
        assert_false(
            this.uow()
                .call("isCollectionScheduledForDeletion", args![old_collection])?,
        );
        Ok(())
    });
}

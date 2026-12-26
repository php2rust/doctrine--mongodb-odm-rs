//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1225Test.php

use crate::php::*;

const GH1225_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1225Document";
const GH1225_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1225EmbeddedDocument";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH1225_DOCUMENT)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embeds").attribute(
            "EmbedMany",
            named! { strategy: "atomicSet", targetDocument: GH1225_EMBEDDED_DOCUMENT },
        ))
        .method("__construct", |this, _| {
            this.set("embeds", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("exampleHook", |_, _| Ok(Value::Null))
        .method_attribute("exampleHook", "PreUpdate", named! {})
        .declare();
    class(GH1225_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("value").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let value = param(a, 0);
            this.set("value", &value)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1225Test",
    ..TestClass::BASE
};

#[test]
fn testRemoveAddEmbeddedDocToExistingDocumentWithPreUpdateHook() {
    run(
        &TEST,
        "testRemoveAddEmbeddedDocToExistingDocumentWithPreUpdateHook",
        |this| {
            let mut doc = new(GH1225_DOCUMENT, &[])?;
            doc.get("embeds")?
                .call("add", args![new(GH1225_EMBEDDED_DOCUMENT, args!["foo"])?])?;
            this.dm().call("persist", args![doc])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            doc = this
                .dm()
                .call("getRepository", args![get_class(args![doc])?])?
                .call("find", args![doc.get("id")?])?;
            let embedded_doc = doc.get("embeds")?.call("first", &[])?;
            doc.get("embeds")?.call("clear", &[])?;
            doc.get("embeds")?.call("add", args![embedded_doc])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            doc = this
                .dm()
                .call("getRepository", args![get_class(args![doc])?])?
                .call("find", args![doc.get("id")?])?;
            assert_count(1, doc.get("embeds")?);
            Ok(())
        },
    );
}

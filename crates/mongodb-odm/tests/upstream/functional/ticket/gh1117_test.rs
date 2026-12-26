//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1117Test.php

use crate::php::*;

const GH1117_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1117Document";
const GH1117_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1117EmbeddedDocument";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH1117_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embeds").attribute(
            "EmbedMany",
            named! { strategy: "set", targetDocument: GH1117_EMBEDDED_DOCUMENT },
        ))
        .method("__construct", |this, _| {
            this.set("embeds", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH1117_EMBEDDED_DOCUMENT)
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
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1117Test",
    ..TestClass::BASE
};

#[test]
fn testAddOnUninitializedCollection() {
    run(&TEST, "testAddOnUninitializedCollection", |this| {
        let mut doc = new(GH1117_DOCUMENT, &[])?;
        doc.get("embeds")?
            .call("add", args![new(GH1117_EMBEDDED_DOCUMENT, args!["one"])?])?;
        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        doc = this
            .dm()
            .call("getRepository", args![get_class(args![doc])?])?
            .call("find", args![doc.get("id")?])?;
        doc.get("embeds")?
            .call("add", args![new(GH1117_EMBEDDED_DOCUMENT, args!["two"])?])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        doc = this
            .dm()
            .call("getRepository", args![get_class(args![doc])?])?
            .call("find", args![doc.get("id")?])?;
        assert_count(2, doc.get("embeds")?);
        assert_equals("one", doc.get("embeds")?.at(0)?.get("value")?);
        assert_equals("two", doc.get("embeds")?.at(1)?.get("value")?);
        Ok(())
    });
}

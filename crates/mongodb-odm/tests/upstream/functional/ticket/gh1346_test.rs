//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1346Test.php

use crate::php::*;

const GH1346_REFERENCED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1346ReferencedDocument";
const GH1346_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1346Document";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH1346_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("references").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: GH1346_REFERENCED_DOCUMENT },
        ))
        .method("__construct", |this, _| {
            this.set("references", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("addReference", |this, a| {
            let other_reference = param(a, 0);
            this.get("references")?
                .call("add", args![other_reference])?;
            Ok(Value::Null)
        })
        .method("getReferences", |this, _| this.get("references"))
        .declare();
    class(GH1346_REFERENCED_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("test").attribute("Field", named! { r#type: "string" }))
        .property(property("id").protected().attribute("Id", named! {}))
        .method("setTest", |this, a| {
            let test = param(a, 0);
            this.set("test", &test)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1346Test",
    ..TestClass::BASE
};

#[test]
fn testPublicProperty() {
    run(&TEST, "testPublicProperty", |this| {
        let referenced1 = new(GH1346_REFERENCED_DOCUMENT, &[])?;
        let mut referenced2 = new(GH1346_REFERENCED_DOCUMENT, &[])?;
        let mut g_h1346_document = new(GH1346_DOCUMENT, &[])?;
        g_h1346_document.call("addReference", args![referenced1])?;

        this.dm().call("persist", args![referenced2])?;
        this.dm().call("persist", args![referenced1])?;
        this.dm().call("persist", args![g_h1346_document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        g_h1346_document = this
            .dm()
            .call("getRepository", args![GH1346_DOCUMENT])?
            .call("find", args![g_h1346_document.call("getId", &[])?])?;
        referenced2 = this
            .dm()
            .call("getRepository", args![GH1346_REFERENCED_DOCUMENT])?
            .call("find", args![referenced2.call("getId", &[])?])?;

        g_h1346_document.call("addReference", args![referenced2])?;

        this.dm().call("persist", args![g_h1346_document])?;
        this.dm().call("flush", &[])?;

        assert_equals(
            2,
            g_h1346_document
                .call("getReferences", &[])?
                .call("count", &[])?,
        );

        this.dm().call("flush", &[])?;
        Ok(())
    });
}

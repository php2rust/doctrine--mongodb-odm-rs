//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH499Test.php

use crate::php::*;

const GH499_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH499Document";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH499_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("refMany").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: GH499_DOCUMENT, storeAs: "id", strategy: "set" },
        ))
        .method("__construct", |this, a| {
            let id = param(a, 0);
            this.set("id", text(&id))?;
            this.set("refMany", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getRefMany", |this, _| this.get("refMany"))
        .method("addRef", |this, a| {
            let doc = param(a, 0);
            this.get("refMany")?
                .call("set", args![doc.call("getId", &[])?, doc])?;
            Ok(Value::Null)
        })
        .method("removeRef", |this, a| {
            let doc = param(a, 0);
            this.get("refMany")?
                .call("remove", args![doc.call("getId", &[])?])?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH499Test",
    ..TestClass::BASE
};

#[test]
fn testSetRefMany() {
    run(&TEST, "testSetRefMany", |this| {
        let mut a_value = new(GH499_DOCUMENT, args![new(OBJECT_ID, &[])?])?;
        let b = new(GH499_DOCUMENT, args![new(OBJECT_ID, &[])?])?;
        let c = new(GH499_DOCUMENT, args![new(OBJECT_ID, &[])?])?;

        a_value.call("addRef", args![b])?;
        a_value.call("addRef", args![c])?;

        this.dm().call("persist", args![a_value])?;
        this.dm().call("persist", args![b])?;
        this.dm().call("persist", args![c])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let collection = this
            .dm()
            .call("getDocumentCollection", args![GH499_DOCUMENT])?;

        a_value = collection.call(
            "findOne",
            args![array! { "_id" => new(OBJECT_ID, args![a_value.call("getId", &[])?])? }],
        )?;

        assert_equals(
            new(OBJECT_ID, args![b.call("getId", &[])?])?,
            a_value.at("refMany")?.at(b.call("getId", &[])?)?,
        );
        assert_equals(
            new(OBJECT_ID, args![c.call("getId", &[])?])?,
            a_value.at("refMany")?.at(c.call("getId", &[])?)?,
        );
        Ok(())
    });
}

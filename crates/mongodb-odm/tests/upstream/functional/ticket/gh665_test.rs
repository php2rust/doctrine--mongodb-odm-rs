//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH665Test.php

use crate::php::*;

const GH665_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH665Document";
const GH665_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH665Embedded";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH665_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embeddedPushAll").attribute(
            "EmbedMany",
            named! { targetDocument: GH665_EMBEDDED, strategy: "pushAll" },
        ))
        .property(property("embeddedAddToSet").attribute(
            "EmbedMany",
            named! { targetDocument: GH665_EMBEDDED, strategy: "addToSet" },
        ))
        .method("__construct", |this, _| {
            this.set("embeddedPushAll", new(ARRAY_COLLECTION, &[])?)?;
            this.set("embeddedAddToSet", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH665_EMBEDDED)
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
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH665Test",
    ..TestClass::BASE
};

#[test]
fn testUseAddToSetStrategyOnEmbeddedDocument() {
    run(&TEST, "testUseAddToSetStrategyOnEmbeddedDocument", |this| {
        let document = new(GH665_DOCUMENT, &[])?;
        document
            .get("embeddedPushAll")?
            .call("add", args![new(GH665_EMBEDDED, args!["foo"])?])?;
        document
            .get("embeddedAddToSet")?
            .call("add", args![new(GH665_EMBEDDED, args!["bar"])?])?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![GH665_DOCUMENT])?
            .call("findOne", args![array! { "embeddedPushAll.name" => "foo" }])?;
        assert_not_null(&check);
        assert_same(document.get("id")?, text(&check.at("_id")?));

        check = this
            .dm()
            .call("getDocumentCollection", args![GH665_DOCUMENT])?
            .call(
                "findOne",
                args![array! { "embeddedAddToSet.name" => "bar" }],
            )?;
        assert_not_null(&check);
        assert_same(document.get("id")?, text(&check.at("_id")?));

        let persisted = this
            .dm()
            .call("createQueryBuilder", args![GH665_DOCUMENT])?
            .call("hydrate", args![false])?
            .call("field", args!["id"])?
            .call("equals", args![document.get("id")?])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        let expected = array! { "_id" => document.get("id")?, "embeddedPushAll" => array![array! { "name" => "foo" }], "embeddedAddToSet" => array![array! { "name" => "bar" }] };

        assert_equals(&expected, &persisted);
        Ok(())
    });
}

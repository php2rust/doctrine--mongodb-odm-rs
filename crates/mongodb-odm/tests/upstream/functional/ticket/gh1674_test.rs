//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1674Test.php

use crate::php::*;

const GH1674_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1674Document";
const GH1674_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1674Embedded";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH1674_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("embedded")
                .protected()
                .attribute("EmbedMany", named! { targetDocument: GH1674_EMBEDDED }),
        )
        .method("__construct", |this, _| {
            this.set("id", new(OBJECT_ID, &[])?)?;
            this.set("embedded", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH1674_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Field", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1674Test",
    ..TestClass::BASE
};

#[test]
fn testElemMatchUsesCorrectMapping() {
    run(&TEST, "testElemMatchUsesCorrectMapping", |this| {
        let builder = this
            .dm()
            .call("createQueryBuilder", args![GH1674_DOCUMENT])?;
        builder.call("field", args!["embedded"])?.call(
            "elemMatch",
            args![
                builder
                    .call("expr", &[])?
                    .call("field", args!["id"])?
                    .call("equals", args![1])?
            ],
        )?;

        assert_same(
            array! { "embedded" => array! { "$elemMatch" => array! { "id" => "1" } } },
            builder.call("getQueryArray", &[])?,
        );
        Ok(())
    });
}

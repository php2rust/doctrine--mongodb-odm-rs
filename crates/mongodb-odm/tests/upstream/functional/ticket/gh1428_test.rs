//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1428Test.php

use crate::php::*;

const GH1428_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1428Document";
const GH1428_NESTED_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1428NestedEmbeddedDocument";
const GH1428_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1428EmbeddedDocument";

/// The classes of the file.
pub fn declare() {
    class(GH1428_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embedded").attribute(
            "EmbedOne",
            named! { targetDocument: GH1428_EMBEDDED_DOCUMENT },
        ))
        .declare();
    class(GH1428_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("nestedEmbedded")
            .attribute("EmbedOne", named! { targetDocument: GH1428_NESTED_EMBEDDED_DOCUMENT, name: "shortNameThatDoesntExist" }))
        .declare();
    class(GH1428_NESTED_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1428Test",
    ..TestClass::BASE
};

#[test]
fn testShortNameLossOnReplacingMiddleEmbeddedDocOfNestedEmbedding() {
    run(
        &TEST,
        "testShortNameLossOnReplacingMiddleEmbeddedDocOfNestedEmbedding",
        |this| {
            let owner = new(GH1428_DOCUMENT, &[])?;
            let nested_embedded = new(GH1428_NESTED_EMBEDDED_DOCUMENT, &[])?;
            this.dm().call("persist", args![owner])?;
            this.dm().call("flush", &[])?;

            owner.set("embedded", new(GH1428_EMBEDDED_DOCUMENT, &[])?)?;
            owner
                .get("embedded")?
                .set("nestedEmbedded", &nested_embedded)?;
            this.dm().call("flush", &[])?;

            owner.set("embedded", new(GH1428_EMBEDDED_DOCUMENT, &[])?)?;
            owner
                .get("embedded")?
                .set("nestedEmbedded", &nested_embedded)?;

            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

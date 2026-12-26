//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH977Test.php

use crate::php::*;

const GH977_TEST_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\GH977TestDocument";

/// The classes of the file.
pub fn declare() {
    class(GH977_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("value1").attribute("Field", named! { r#type: "string" }))
        .property(property("value2").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\GH977Test",
    ..TestClass::BASE
};

#[test]
fn testAutoRecompute() {
    run(&TEST, "testAutoRecompute", |this| {
        let mut d = new(GH977_TEST_DOCUMENT, &[])?;
        d.set("value1", "Value 1")?;
        this.dm().call("persist", args![d])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        d = this
            .dm()
            .call("getRepository", args![get_class(args![d])?])?
            .call("findOneBy", args![array! { "value1" => "Value 1" }])?;
        d.set("value1", "Changed")?;
        this.uow().call(
            "computeChangeSet",
            args![
                this.dm()
                    .call("getClassMetadata", args![get_class(args![d])?])?,
                d
            ],
        )?;
        let change_set = this.uow().call("getDocumentChangeSet", args![d])?;
        if isset(|| Ok(change_set.at("value1")?)) {
            d.set("value2", "v1 has changed")?;
        }

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        d = this
            .dm()
            .call("getRepository", args![get_class(args![d])?])?
            .call("findOneBy", args![array! { "value1" => "Changed" }])?;
        assert_not_null(&d);
        assert_equals("v1 has changed", d.get("value2")?);
        Ok(())
    });
}

#[test]
fn testRefreshClearsChangeSet() {
    run(&TEST, "testRefreshClearsChangeSet", |this| {
        let mut d = new(GH977_TEST_DOCUMENT, &[])?;
        d.set("value1", "Value 1")?;
        this.dm().call("persist", args![d])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        d = this
            .dm()
            .call("getRepository", args![get_class(args![d])?])?
            .call("findOneBy", args![array! { "value1" => "Value 1" }])?;
        d.set("value1", "Changed")?;
        this.uow().call(
            "computeChangeSet",
            args![
                this.dm()
                    .call("getClassMetadata", args![get_class(args![d])?])?,
                d
            ],
        )?;
        this.dm().call("refresh", args![d])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        d = this
            .dm()
            .call("getRepository", args![get_class(args![d])?])?
            .call("findOneBy", args![array! { "value1" => "Value 1" }])?;
        assert_not_null(&d);
        Ok(())
    });
}

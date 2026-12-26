//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1435Test.php

use crate::php::*;

const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const GH1435_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1435Document";
const GH1435_DOCUMENT_INCREMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1435DocumentIncrement";

/// The classes of the file.
pub fn declare() {
    class(GH1435_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string", nullable: true }))
        .declare();
    class(GH1435_DOCUMENT_INCREMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "increment" }))
        .property(property("name").attribute("Field", named! { r#type: "string", nullable: true }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1435Test",
    ..TestClass::BASE
};

#[test]
fn testUpsert() {
    run(&TEST, "testUpsert", |this| {
        let id = text(&new(OBJECT_ID, &[])?).to_value();

        let mut document = new(GH1435_DOCUMENT, &[])?;
        document.set("id", &id)?;
        document.set("name", "test")?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this.dm().call("find", args![GH1435_DOCUMENT, id])?;
        assert_not_null(&document);
        assert_equals("test", document.get("name")?);
        Ok(())
    });
}

#[test]
fn testUpsertWithIncrement() {
    run(&TEST, "testUpsertWithIncrement", |this| {
        let id = 10.to_value();

        let mut document = new(GH1435_DOCUMENT_INCREMENT, &[])?;
        document.set("id", &id)?;
        document.set("name", "test")?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("find", args![GH1435_DOCUMENT_INCREMENT, id])?;
        assert_not_null(&document);
        assert_equals("test", document.get("name")?);
        Ok(())
    });
}

#[test]
fn testUpdateWithIncrement() {
    run(&TEST, "testUpdateWithIncrement", |this| {
        let mut document = new(GH1435_DOCUMENT_INCREMENT, &[])?;
        document.set("name", "test")?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![GH1435_DOCUMENT_INCREMENT])?
            .call("findOneBy", args![array![]])?;
        assert_not_null(&document);
        assert_equals("test", document.get("name")?);

        document.set("id", ops::add(&document.get("id")?, &5.to_value())?)?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![GH1435_DOCUMENT_INCREMENT])?
            .call("findOneBy", args![array![]])?;
        assert_not_null(&document);
        assert_same(1, document.get("id")?);
        Ok(())
    });
}

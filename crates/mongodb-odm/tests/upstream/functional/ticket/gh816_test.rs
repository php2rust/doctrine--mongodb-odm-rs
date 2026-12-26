//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH816Test.php

use crate::php::*;

const GH816_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH816Document";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

/// The classes of the file.
pub fn declare() {
    class(GH816_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("title").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH816Test",
    ..TestClass::BASE
};

#[test]
fn testPersistAfterDetachWithIdSet() {
    run(&TEST, "testPersistAfterDetachWithIdSet", |this| {
        let d = new(GH816_DOCUMENT, &[])?;
        d.set("id", new(OBJECT_ID, &[])?)?;
        assert_empty(
            this.dm()
                .call("getRepository", args![GH816_DOCUMENT])?
                .call("findAll", &[])?,
        );
        this.dm().call("persist", args![d])?;
        this.dm().call("detach", args![d])?;
        this.dm().call("flush", &[])?;
        assert_empty(
            this.dm()
                .call("getRepository", args![GH816_DOCUMENT])?
                .call("findAll", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testPersistAfterDetachWithTitleSet() {
    run(&TEST, "testPersistAfterDetachWithTitleSet", |this| {
        let d = new(GH816_DOCUMENT, &[])?;
        d.set("title", "Test")?;
        assert_empty(
            this.dm()
                .call("getRepository", args![GH816_DOCUMENT])?
                .call("findAll", &[])?,
        );
        this.dm().call("persist", args![d])?;
        this.dm().call("detach", args![d])?;
        this.dm().call("flush", &[])?;
        assert_empty(
            this.dm()
                .call("getRepository", args![GH816_DOCUMENT])?
                .call("findAll", &[])?,
        );
        Ok(())
    });
}

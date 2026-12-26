//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReadOnlyDocumentTest.php

use crate::php::*;

const READ_ONLY_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadOnlyDocument";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

/// The classes of the file.
pub fn declare() {
    class(READ_ONLY_DOCUMENT)
        .attribute("Document", named! { readOnly: true })
        .property(property("id").attribute("Id", named! {}))
        .property(property("value").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let value = param(a, 0);
            this.set("value", &value)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadOnlyDocumentTest",
    ..TestClass::BASE
};

#[test]
fn testCanBeInserted() {
    run(&TEST, "testCanBeInserted", |this| {
        let mut rod = new(READ_ONLY_DOCUMENT, args!["yay"])?;
        this.dm().call("persist", args![rod])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        rod = this
            .dm()
            .call("find", args![READ_ONLY_DOCUMENT, rod.get("id")?])?;
        assert_not_null(&rod);
        assert_same("yay", rod.get("value")?);
        Ok(())
    });
}

#[test]
fn testCanBeUpserted() {
    run(&TEST, "testCanBeUpserted", |this| {
        let mut rod = new(READ_ONLY_DOCUMENT, args!["yay"])?;
        rod.set("id", new(OBJECT_ID, &[])?)?;
        this.dm().call("persist", args![rod])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        rod = this
            .dm()
            .call("find", args![READ_ONLY_DOCUMENT, rod.get("id")?])?;
        assert_not_null(&rod);
        assert_same("yay", rod.get("value")?);
        Ok(())
    });
}

#[test]
fn testCanBeRemoved() {
    run(&TEST, "testCanBeRemoved", |this| {
        let mut rod = new(READ_ONLY_DOCUMENT, args!["yay"])?;
        this.dm().call("persist", args![rod])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        rod = this
            .dm()
            .call("find", args![READ_ONLY_DOCUMENT, rod.get("id")?])?;
        this.dm().call("remove", args![rod])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        rod = this
            .dm()
            .call("find", args![READ_ONLY_DOCUMENT, rod.get("id")?])?;
        assert_null(&rod);
        Ok(())
    });
}

#[test]
fn testChangingValueDoesNotProduceChangeSet() {
    run(&TEST, "testChangingValueDoesNotProduceChangeSet", |this| {
        let rod = new(READ_ONLY_DOCUMENT, args!["yay"])?;
        this.dm().call("persist", args![rod])?;
        this.dm().call("flush", &[])?;
        rod.set("value", "o.O")?;
        this.uow().call(
            "recomputeSingleDocumentChangeSet",
            args![
                this.dm()
                    .call("getClassMetadata", args![READ_ONLY_DOCUMENT])?,
                rod
            ],
        )?;
        assert_empty(this.uow().call("getDocumentChangeSet", args![rod])?);
        Ok(())
    });
}

#[test]
fn testCantBeUpdated() {
    run(&TEST, "testCantBeUpdated", |this| {
        let mut rod = new(READ_ONLY_DOCUMENT, args!["yay"])?;
        this.dm().call("persist", args![rod])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        rod = this
            .dm()
            .call("find", args![READ_ONLY_DOCUMENT, rod.get("id")?])?;
        rod.set("value", "o.O")?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        rod = this
            .dm()
            .call("find", args![READ_ONLY_DOCUMENT, rod.get("id")?])?;
        assert_same("yay", rod.get("value")?);
        Ok(())
    });
}

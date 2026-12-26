//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2730Test.php

use crate::php::*;

const GH2730: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2730";

/// The classes of the file.
pub fn declare() {
    class(GH2730)
        .attribute("Document", named! {})
        .property(
            typed_property("id", "?string")
                .default(Value::Null)
                .attribute("Id", named! {}),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2730Test",
    ..TestClass::BASE
};

#[test]
fn testUniqueObjectIdentifier() {
    run(&TEST, "testUniqueObjectIdentifier", |this| {
        let mut document = new(GH2730, &[])?;
        let oid = spl_object_hash(args![document])?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        let id = document.get("id")?;

        // Remove the document
        this.dm().call("remove", args![document])?;
        this.dm().call("flush", &[])?;

        // Remove the last reference to the document
        document = Value::Null;

        // Create a new document
        document = new(GH2730, &[])?;
        this.dm().call("persist", args![document])?;

        // If this assertion fails in a future version of PHP, this test case can be skipped.
        assert_same(&oid, spl_object_hash(args![document])?);
        assert_not_equals(document.get("id")?, &id);
        assert_count(
            1,
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("getScheduledDocumentInsertions", &[])?,
        );
        assert_count(
            0,
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("getScheduledDocumentUpserts", &[])?,
        );

        this.dm().call("flush", &[])?;

        assert_same(1, countDocuments(this, &[])?);
        Ok(())
    });
}

#[test]
fn testRemoveFlushPersist() {
    run(&TEST, "testRemoveFlushPersist", |this| {
        let document = new(GH2730, &[])?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        let id = document.get("id")?;

        // Remove the document
        this.dm().call("remove", args![document])?;
        this.dm().call("flush", &[])?;

        // Re-persist the same document
        this.dm().call("persist", args![document])?;
        assert_equals(document.get("id")?, &id);
        assert_count(
            0,
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("getScheduledDocumentInsertions", &[])?,
        );
        assert_count(
            1,
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("getScheduledDocumentUpserts", &[])?,
        );

        this.dm().call("flush", &[])?;

        assert_same(1, countDocuments(this, &[])?);
        Ok(())
    });
}

#[test]
fn testRemovePersist() {
    run(&TEST, "testRemovePersist", |this| {
        let document = new(GH2730, &[])?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        let id = document.get("id")?;

        // Remove the document
        this.dm().call("remove", args![document])?;

        // Re-persist the same document
        this.dm().call("persist", args![document])?;

        assert_equals(document.get("id")?, &id);
        assert_count(
            0,
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("getScheduledDocumentInsertions", &[])?,
        );
        assert_count(
            1,
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("getScheduledDocumentUpserts", &[])?,
        );

        this.dm().call("flush", &[])?;

        assert_same(1, countDocuments(this, &[])?);
        Ok(())
    });
}

fn countDocuments(this: &Case, _: &[Value]) -> R {
    this.dm()
        .call("getDocumentCollection", args![GH2730])?
        .call("countDocuments", &[])
}

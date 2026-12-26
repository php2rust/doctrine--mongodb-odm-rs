//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH3088Test.php

use crate::php::*;

const GH3088: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH3088";

/// The classes of the file.
pub fn declare() {
    class(GH3088)
        .attribute("Document", named! {})
        .property(
            typed_property("id", "?string")
                .default(Value::Null)
                .attribute("Id", named! {}),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH3088Test",
    ..TestClass::BASE
};

#[test]
fn testRemoveBeforeFlushThenPersistNewDocument() {
    run(
        &TEST,
        "testRemoveBeforeFlushThenPersistNewDocument",
        |this| {
            let mut document = new(GH3088, &[])?;
            let oid = spl_object_id(args![document])?;
            this.dm().call("persist", args![document])?;

            // Remove the document before it was written
            this.dm().call("remove", args![document])?;
            assert_count(
                0,
                this.dm()
                    .call("getUnitOfWork", &[])?
                    .call("getScheduledDocumentInsertions", &[])?,
            );

            // Remove the last reference to the document
            document = Value::Null;

            // Create a new document
            document = new(GH3088, &[])?;

            // If this assertion fails in a future version of PHP, this test case can be skipped.
            assert_same(&oid, spl_object_id(args![document])?);
            assert_null(
                this.dm()
                    .call("getUnitOfWork", &[])?
                    .call("getDocumentIdentifier", args![document])?,
            );

            this.dm().call("persist", args![document])?;
            assert_count(
                1,
                this.dm()
                    .call("getUnitOfWork", &[])?
                    .call("getScheduledDocumentInsertions", &[])?,
            );

            this.dm().call("flush", &[])?;

            assert_same(1, countDocuments(this, &[])?);
            Ok(())
        },
    );
}

#[test]
fn testNewDocumentReusingTheObjectIdIsNotReportedAsManaged() {
    run(
        &TEST,
        "testNewDocumentReusingTheObjectIdIsNotReportedAsManaged",
        |this| {
            let mut document = new(GH3088, &[])?;
            let oid = spl_object_id(args![document])?;
            this.dm().call("persist", args![document])?;
            let id = document.get("id")?;

            this.dm().call("remove", args![document])?;
            document = Value::Null;

            // Create a new document, reusing the object id of the removed one
            document = new(GH3088, &[])?;

            // If this assertion fails in a future version of PHP, this test case can be skipped.
            assert_same(&oid, spl_object_id(args![document])?);

            // Another document takes the identifier generated for the removed one
            let other = new(GH3088, &[])?;
            other.set("id", &id)?;
            this.dm().call("persist", args![other])?;
            assert_true(
                this.dm()
                    .call("getUnitOfWork", &[])?
                    .call("isInIdentityMap", args![other])?,
            );

            assert_false(
                this.dm()
                    .call("getUnitOfWork", &[])?
                    .call("isInIdentityMap", args![document])?,
            );
            Ok(())
        },
    );
}

fn countDocuments(this: &Case, _: &[Value]) -> R {
    this.dm()
        .call("getDocumentCollection", args![GH3088])?
        .call("countDocuments", &[])
}

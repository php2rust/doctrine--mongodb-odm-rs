//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH580Test.php

use crate::php::*;

const GH580_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH580Document";
const BULK_WRITE_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\BulkWriteException";

/// The classes of the file.
pub fn declare() {
    class(GH580_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("name")
                .attribute("Field", named! { r#type: "string" })
                .attribute("Index", named! { unique: true }),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH580Test",
    ..TestClass::BASE
};

#[test]
fn testDocumentPersisterShouldClearQueuedInsertsOnMongoException() {
    run(
        &TEST,
        "testDocumentPersisterShouldClearQueuedInsertsOnMongoException",
        |this| {
            let class_value = GH580_DOCUMENT.to_value();

            let schema_manager = this.dm().call("getSchemaManager", &[])?;
            schema_manager.call("updateDocumentIndexes", args![class_value])?;

            let repository = this.dm().call("getRepository", args![class_value])?;

            assert_empty(repository.call("findAll", &[])?);

            // Create, persist and flush initial object
            let mut doc1 = new(GH580_DOCUMENT, &[])?;
            doc1.set("name", "foo")?;

            this.dm().call("persist", args![doc1])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            // Create, persist and flush a second, duplicate object
            let doc2 = new(GH580_DOCUMENT, &[])?;
            doc2.set("name", "foo")?;
            this.dm().call("persist", args![doc2])?;

            let result = (|| -> R<()> {
                this.dm().call("flush", &[])?;
                fail("Expected BulkWriteException for duplicate value");
                Ok(())
            })();
            match result {
                Ok(()) => {}
                Err(thrown) if thrown_is(&thrown, BULK_WRITE_EXCEPTION) => {}
                Err(thrown) => return Err(thrown),
            }

            this.dm().call("clear", &[])?;

            // Remove initial object
            doc1 = repository.call("findOneBy", args![array! { "name" => "foo" }])?;
            this.dm().call("remove", args![doc1])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            // Create a third object
            let doc3 = new(GH580_DOCUMENT, &[])?;
            doc3.set("name", "bar")?;
            this.dm().call("persist", args![doc3])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            // Repository should contain one object, but may contain two if the
            // DocumentPersister was not cleaned up.
            assert_count(1, repository.call("findAll", &[])?);
            Ok(())
        },
    );
}

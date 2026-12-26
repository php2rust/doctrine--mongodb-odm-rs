//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH928Test.php

use crate::php::*;

const GH928_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH928Document";

/// The classes of the file.
pub fn declare() {
    class(GH928_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH928Test",
    ..TestClass::BASE
};

#[test]
fn testNullIdCriteriaShouldNotRemoveEverything() {
    run(
        &TEST,
        "testNullIdCriteriaShouldNotRemoveEverything",
        |this| {
            let doc_a = new(GH928_DOCUMENT, &[])?;
            let doc_b = new(GH928_DOCUMENT, &[])?;

            this.dm().call("persist", args![doc_a])?;
            this.dm().call("persist", args![doc_b])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let collection = this
                .dm()
                .call("getDocumentCollection", args![GH928_DOCUMENT])?;

            assert_equals(2, collection.call("count", &[])?);

            let qb = this
                .dm()
                .call("createQueryBuilder", args![GH928_DOCUMENT])?
                .call("remove", &[])?
                .call("field", args!["id"])?
                .call("equals", args![Value::Null])?
                .call("getQuery", &[])?
                .call("execute", &[])?;

            assert_equals(2, collection.call("count", &[])?);
            Ok(())
        },
    );
}

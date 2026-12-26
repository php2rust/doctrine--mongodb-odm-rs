//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH880Test.php

use crate::php::*;

const GH880_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH880Document";

/// The classes of the file.
pub fn declare() {
    class(GH880_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("status").attribute("Field", named! { r#type: "string" }))
        .property(property("category").attribute("Field", named! { r#type: "int" }))
        .method("__construct", |this, a| {
            let status = param_or(a, 0, "");
            let category = param_or(a, 1, 0);
            this.set("status", &status)?;
            this.set("category", &category)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH880Test",
    ..TestClass::BASE
};

#[test]
fn test880() {
    run(&TEST, "test880", |this| {
        let mut docs = array![];
        docs.write(&[Step::Push], new(GH880_DOCUMENT, args!["hello", 1])?)?;
        docs.write(&[Step::Push], new(GH880_DOCUMENT, args!["world", 1])?)?;
        for (_, doc) in docs.each()? {
            this.dm().call("persist", args![doc])?;
        }

        this.dm().call("flush", &[])?;
        let mut query = this
            .dm()
            .call("createQueryBuilder", args![GH880_DOCUMENT])?;
        let mut cursor = query
            .call("find", &[])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        for (_, c) in cursor.each()? {
            assert_equals(1, c.get("category")?);
        }

        query = this
            .dm()
            .call("createQueryBuilder", args![GH880_DOCUMENT])?;
        query
            .call("updateMany", &[])?
            .call("field", args!["category"])?
            .call("equals", args![1])?
            .call("field", args!["category"])?
            .call("set", args![3])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        query = this
            .dm()
            .call("createQueryBuilder", args![GH880_DOCUMENT])?;

        // here ->refresh() was needed for the test to pass
        cursor = query
            .call("find", &[])?
            .call("refresh", &[])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        for (_, c) in cursor.each()? {
            assert_equals(3, c.get("category")?);
        }
        Ok(())
    });
}

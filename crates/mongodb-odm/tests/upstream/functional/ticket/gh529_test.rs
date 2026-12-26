//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH529Test.php

use crate::php::*;

const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const GH529_AUTO_ID_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH529AutoIdDocument";
const GH529_CUSTOM_ID_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH529CustomIdDocument";
const GH529_INT_ID_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH529IntIdDocument";

/// The classes of the file.
pub fn declare() {
    class(GH529_AUTO_ID_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(GH529_CUSTOM_ID_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "none", r#type: "custom_id" }))
        .declare();
    class(GH529_INT_ID_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "none", r#type: "int" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH529Test",
    ..TestClass::BASE
};

#[test]
fn testAutoIdWithConsistentValues() {
    run(&TEST, "testAutoIdWithConsistentValues", |this| {
        let identifier = new(OBJECT_ID, &[])?;
        let mut doc = new(GH529_AUTO_ID_DOCUMENT, &[])?;
        doc.set("id", &identifier)?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        doc = this
            .dm()
            .call("find", args![get_class(args![doc])?, doc.get("id")?])?;

        assert_not_null(&doc);
        assert_equals(&identifier, doc.get("id")?);
        Ok(())
    });
}

#[test]
fn testCustomIdType() {
    run(&TEST, "testCustomIdType", |this| {
        // All values are consistent for CustomIdType, since the PHP and DB
        // conversions return the value as-is.
        let mut doc = new(GH529_CUSTOM_ID_DOCUMENT, &[])?;
        doc.set("id", "foo")?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        doc = this
            .dm()
            .call("find", args![get_class(args![doc])?, doc.get("id")?])?;

        assert_not_null(&doc);
        assert_same("foo", doc.get("id")?);
        Ok(())
    });
}

#[test]
fn testIntIdWithConsistentValues() {
    run(&TEST, "testIntIdWithConsistentValues", |this| {
        let mut doc = new(GH529_INT_ID_DOCUMENT, &[])?;
        doc.set("id", 1)?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        doc = this
            .dm()
            .call("find", args![get_class(args![doc])?, doc.get("id")?])?;

        assert_not_null(&doc);
        assert_same(1, doc.get("id")?);
        Ok(())
    });
}

#[test]
fn testIntIdWithInconsistentValues() {
    run(&TEST, "testIntIdWithInconsistentValues", |this| {
        let mut doc = new(GH529_INT_ID_DOCUMENT, &[])?;
        doc.set("id", 3.14)?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        doc = this
            .dm()
            .call("find", args![get_class(args![doc])?, doc.get("id")?])?;

        assert_not_null(&doc);
        assert_not_equals(3.14, doc.get("id")?);
        Ok(())
    });
}

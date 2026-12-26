//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM62Test.php

use crate::php::*;

const MODM62_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM62Document";

/// The classes of the file.
pub fn declare() {
    class(MODM62_DOCUMENT)
        .attribute("Document", named! { collection: "modm62_users" })
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("b")
                .default(array!["ok"])
                .attribute("Field", named! { r#type: "collection" }),
        )
        .method("setB", |this, a| {
            let b = param(a, 0);
            this.set("b", &b)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM62Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let mut test = new(MODM62_DOCUMENT, &[])?;
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![test])?;

        test.call("setB", args![array!["test", "test2"]])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("find", args![MODM62_DOCUMENT, test.get("id")?])?;
        assert_equals(array!["test", "test2"], test.get("b")?);
        Ok(())
    });
}

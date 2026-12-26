//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM48Test.php

use crate::php::*;

const MODM48_A: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM48A";
const MODM48_B: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM48B";

/// The classes of the file.
pub fn declare() {
    class(MODM48_A)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("b").attribute("EmbedOne", named! { targetDocument: MODM48_B }))
        .method("getId", |this, _| this.get("id"))
        .method("getB", |this, _| this.get("b"))
        .method("setB", |this, a| {
            let b = param(a, 0);
            this.set("b", &b)?;
            Ok(Value::Null)
        })
        .declare();
    class(MODM48_B)
        .attribute("EmbeddedDocument", named! {})
        .property(property("val").attribute("Field", named! { r#type: "string" }))
        .method("setVal", |this, a| {
            let val = param(a, 0);
            this.set("val", &val)?;
            Ok(Value::Null)
        })
        .method("getVal", |this, _| this.get("val"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM48Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let mut a_value = new(MODM48_A, &[])?;
        a_value.set("b", new(MODM48_B, &[])?)?;
        this.dm().call("persist", args![a_value])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        a_value = this
            .dm()
            .call("find", args![MODM48_A, a_value.get("id")?])?;
        assert_not_null(&a_value);

        a_value.call("getB", &[])?.call("setVal", args!["test"])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        a_value = this
            .dm()
            .call("find", args![MODM48_A, a_value.get("id")?])?;
        assert_equals("test", a_value.call("getB", &[])?.call("getVal", &[])?);
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM45Test.php

use crate::php::*;

const MODM45_A: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM45A";
const MODM45_B: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM45B";

/// The classes of the file.
pub fn declare() {
    class(MODM45_A)
        .attribute("Document", named! { collection: "modm45_test" })
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("b")
                .protected()
                .attribute("EmbedOne", named! { targetDocument: MODM45_B }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("getB", |this, _| this.get("b"))
        .method("setB", |this, a| {
            let b = param(a, 0);
            this.set("b", &b)?;
            Ok(Value::Null)
        })
        .declare();
    class(MODM45_B)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("val")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("setVal", |this, a| {
            let val = param(a, 0);
            this.set("val", &val)?;
            Ok(Value::Null)
        })
        .method("getVal", |this, _| this.get("val"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM45Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let mut a_value = new(MODM45_A, &[])?;
        a_value.call("setB", args![new(MODM45_B, &[])?])?;

        this.dm().call("persist", args![a_value])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        a_value = this
            .dm()
            .call("find", args![MODM45_A, a_value.call("getId", &[])?])?;
        let c = Value::Bool(!a_value.call("getB", &[])?.is_null());
        assert_true(&c);

        // returns false, while expecting true
        Ok(())
    });
}

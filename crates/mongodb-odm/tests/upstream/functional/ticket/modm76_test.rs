//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM76Test.php

use crate::php::*;

const MODM76_C: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM76C";
const MODM76_B: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM76B";
const MODM76_A: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM76A";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(MODM76_A)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("test")
                .protected()
                .default("test")
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("b")
                .protected()
                .attribute("EmbedMany", named! { targetDocument: MODM76_B }),
        )
        .property(
            property("c")
                .protected()
                .attribute("ReferenceMany", named! { targetDocument: MODM76_C }),
        )
        .method("__construct", |this, a| {
            let b = param(a, 0);
            let c = param(a, 1);
            this.set("b", new(ARRAY_COLLECTION, args![b])?)?;
            this.set("c", new(ARRAY_COLLECTION, args![c])?)?;
            Ok(Value::Null)
        })
        .method("getB", |this, _| this.get("b"))
        .method("getC", |this, _| this.get("c"))
        .method("getId", |this, _| this.get("id"))
        .declare();
    class(MODM76_B)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("c")
                .protected()
                .attribute("ReferenceOne", named! { targetDocument: MODM76_C }),
        )
        .method("__construct", |this, a| {
            let c = param(a, 0);
            this.set("c", &c)?;
            Ok(Value::Null)
        })
        .method("getC", |this, _| this.get("c"))
        .declare();
    class(MODM76_C)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM76Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let c1 = new(MODM76_C, &[])?;
        let c2 = new(MODM76_C, &[])?;

        let b = new(MODM76_B, args![c1])?;
        let a_value = new(MODM76_A, args![array![b], array![c1]])?;

        this.dm().call("persist", args![a_value])?;
        this.dm().call("persist", args![b])?;
        this.dm().call("persist", args![c1])?;
        this.dm().call("persist", args![c2])?;
        this.dm().call("flush", &[])?;

        assert_not_null(a_value.call("getId", &[])?);
        Ok(())
    });
}

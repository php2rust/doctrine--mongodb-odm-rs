//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM66Test.php

use crate::php::*;

const MODM52_B: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM52B";
const MODM52_A: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM52A";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(MODM52_A)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("b").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: MODM52_B, cascade: "all" },
        ))
        .method("__construct", |this, a| {
            let b = param(a, 0);
            this.set("b", new(ARRAY_COLLECTION, args![b])?)?;
            Ok(Value::Null)
        })
        .method("getB", |this, _| this.get("b"))
        .declare();
    class(MODM52_B)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("value")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let v = param(a, 0);
            this.set("value", &v)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM66Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let b1 = new(MODM52_B, args!["first"])?;
        let a_value = new(MODM52_A, args![array![b1]])?;
        this.dm().call("persist", args![a_value])?;
        this.dm().call("flush", &[])?;
        let b2 = new(MODM52_B, args!["second"])?;
        a_value.call("getB", &[])?.call("add", args![b2])?;
        this.dm().call("flush", &[])?;

        this.dm().call("refresh", args![a_value])?;
        let b = a_value.call("getB", &[])?.call("toArray", &[])?;

        assert_count(2, &b);

        assert_equals(
            array![b1.call("getId", &[])?, b2.call("getId", &[])?],
            array![b.at(0)?.call("getId", &[])?, b.at(1)?.call("getId", &[])?],
        );
        Ok(())
    });
}

#[test]
fn testRefresh() {
    run(&TEST, "testRefresh", |this| {
        let b1 = new(MODM52_B, args!["first"])?;
        let a_value = new(MODM52_A, args![array![b1]])?;
        this.dm().call("persist", args![a_value])?;
        this.dm().call("flush", &[])?;
        let b2 = new(MODM52_B, args!["second"])?;

        this.dm().call("refresh", args![a_value])?;

        a_value.call("getB", &[])?.call("add", args![b2])?;
        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![a_value])?;
        let b = a_value.call("getB", &[])?.call("toArray", &[])?;

        assert_count(2, &b);

        assert_equals(
            array![b1.call("getId", &[])?, b2.call("getId", &[])?],
            array![b.at(0)?.call("getId", &[])?, b.at(1)?.call("getId", &[])?],
        );
        Ok(())
    });
}

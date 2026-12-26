//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM52Test.php

use crate::php::*;

const MODM52_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM52Embedded";
const MODM52_DOC: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM52Doc";
const MODM52_CONTAINER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM52Container";

/// The classes of the file.
pub fn declare() {
    // @ODM\MappedSuperClass
    class(MODM52_CONTAINER)
        .property(property("value").attribute("Field", named! { r#type: "string" }))
        .property(property("items").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: MODM52_EMBEDDED, strategy: "set" },
        ))
        .method("__construct", |this, a| {
            let items = param(a, 0);
            let value = param(a, 1);
            if items.is_truthy() {
                this.set("items", &items)?;
            }

            this.set("value", &value)?;
            Ok(Value::Null)
        })
        .method("getItems", |this, _| this.get("items"))
        .method("getItem", |this, a| {
            let index = param(a, 0);
            this.get("items")?.at(&index)
        })
        .method("removeItem", |this, a| {
            let i = param(a, 0);
            this.clone().unset(&[property_step("items"), at(&i)])?;
            Ok(Value::Null)
        })
        .declare();
    class(MODM52_EMBEDDED)
        .extends(MODM52_CONTAINER)
        .attribute("EmbeddedDocument", named! {})
        .declare();
    class(MODM52_DOC)
        .extends(MODM52_CONTAINER)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM52Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let emb = new(
            MODM52_EMBEDDED,
            args![
                array![
                    new(MODM52_EMBEDDED, args![Value::Null, "c1"])?,
                    new(MODM52_EMBEDDED, args![Value::Null, "c2"])?
                ],
                "b"
            ],
        )?;
        let doc = new(MODM52_DOC, args![array![emb], "a"])?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;

        this.dm().call("refresh", args![doc])?;

        // change nested embedded collection:
        doc.call("getItem", args![0])?
            .call("removeItem", args![1])?;
        let before = Value::Int(
            doc.call("getItem", args![0])?
                .call("getItems", &[])?
                .count()?,
        );

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![doc])?;

        let after = Value::Int(
            doc.call("getItem", args![0])?
                .call("getItems", &[])?
                .count()?,
        );
        assert_equals(1, &before);
        assert_equals(1, &after);
        Ok(())
    });
}

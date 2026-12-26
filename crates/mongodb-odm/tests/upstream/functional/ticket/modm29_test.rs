//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM29Test.php

use crate::php::*;

const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const MODM29_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM29Embedded";
const MODM29_DOC: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM29Doc";

/// The classes of the file.
pub fn declare() {
    class(MODM29_DOC)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("collection").protected().attribute(
            "EmbedMany",
            named! { targetDocument: MODM29_EMBEDDED, strategy: "set" },
        ))
        .method("__construct", |this, a| {
            let c = param(a, 0);
            this.call("set", args![c])?;
            Ok(Value::Null)
        })
        .method("set", |this, a| {
            let c = param(a, 0);
            this.set("collection", &c)?;
            Ok(Value::Null)
        })
        .method("get", |this, _| this.get("collection"))
        .declare();
    class(MODM29_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("val")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let val = param(a, 0);
            this.call("set", args![val])?;
            Ok(Value::Null)
        })
        .method("get", |this, _| this.get("val"))
        .method("set", |this, a| {
            let val = param(a, 0);
            this.set("val", &val)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM29Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let mut collection = new(
            ARRAY_COLLECTION,
            args![array![
                new(MODM29_EMBEDDED, args!["0"])?,
                new(MODM29_EMBEDDED, args!["1"])?,
                new(MODM29_EMBEDDED, args!["2"])?
            ]],
        )?;

        // TEST CASE:
        let doc = new(MODM29_DOC, args![collection])?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;

        // place element '0' after '1'
        collection = new(
            ARRAY_COLLECTION,
            args![array![
                collection.at(1)?,
                collection.at(0)?,
                collection.at(2)?
            ]],
        )?;

        doc.call("set", args![collection])?;

        // changing value together with reordering causes issue when saving:
        collection.at(1)?.call("set", args!["tmp"])?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;

        this.dm().call("refresh", args![doc])?;

        let mut array_value = array![];
        for (_, value) in doc.call("get", &[])?.each()? {
            array_value.write(&[Step::Push], value.call("get", &[])?)?;
        }

        assert_equals(array!["1", "tmp", "2"], &array_value);
        Ok(())
    });
}

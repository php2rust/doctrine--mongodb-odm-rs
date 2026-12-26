//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM116Test.php

use crate::php::*;

const MODM116_PARENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM116Parent";
const MODM116_CHILD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM116Child";

/// The classes of the file.
pub fn declare() {
    class(MODM116_PARENT)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "COLLECTION_PER_CLASS" })
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("child")
                .private()
                .attribute("ReferenceOne", named! { targetDocument: MODM116_CHILD }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getChild", |this, _| this.get("child"))
        .method("setChild", |this, a| {
            let child = param(a, 0);
            this.set("child", &child)?;
            Ok(Value::Null)
        })
        .declare();
    class(MODM116_CHILD)
        .extends(MODM116_PARENT)
        .attribute("Document", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM116Test",
    ..TestClass::BASE
};

#[test]
fn testIssue() {
    run(&TEST, "testIssue", |this| {
        let mut parent = new(MODM116_PARENT, &[])?;
        parent.call("setName", args!["test"])?;
        parent.call("setChild", args![new(MODM116_CHILD, &[])?])?;
        this.dm()
            .call("persist", args![parent.call("getChild", &[])?])?;
        this.dm().call("persist", args![parent])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        parent = this.dm().call(
            "find",
            args![get_class(args![parent])?, parent.call("getId", &[])?],
        )?;

        parent.call("getChild", &[])?.call("setName", args!["ok"])?;
        this.dm().call("flush", &[])?;

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![parent])?])?
            .call("find", &[])?
            .call("toArray", &[])?;
        check = array_values(args![check])?;
        assert_count(1, &check);
        assert_equals("test", check.at(0)?.at("name")?);

        check = this
            .dm()
            .call(
                "getDocumentCollection",
                args![get_class(args![parent.call("getChild", &[])?])?],
            )?
            .call("find", &[])?
            .call("toArray", &[])?;
        check = array_values(args![check])?;
        assert_count(1, &check);
        assert_equals("ok", check.at(0)?.at("name")?);
        Ok(())
    });
}

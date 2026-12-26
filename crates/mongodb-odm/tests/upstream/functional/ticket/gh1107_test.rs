//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1107Test.php

use crate::php::*;

const GH1107_CHILD_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1107ChildClass";
const GH1107_PARENT_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1107ParentClass";

/// The classes of the file.
pub fn declare() {
    class(GH1107_PARENT_CLASS)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .property(property("id").attribute("Id", named! { strategy: "NONE" }))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH1107_CHILD_CLASS)
        .extends(GH1107_PARENT_CLASS)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "AUTO" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1107Test",
    ..TestClass::BASE
};

#[test]
fn testOverrideIdStrategy() {
    run(&TEST, "testOverrideIdStrategy", |this| {
        let child_obj = new(GH1107_CHILD_CLASS, &[])?;
        child_obj.set("name", "ChildObject")?;
        this.dm().call("persist", args![child_obj])?;
        this.dm().call("flush", &[])?;
        assert_not_null(child_obj.get("id")?);
        Ok(())
    });
}

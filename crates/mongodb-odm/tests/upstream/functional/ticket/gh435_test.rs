//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH435Test.php

use crate::php::*;

const GH435_PARENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH435Parent";
const GH435_CHILD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH435Child";

/// The classes of the file.
pub fn declare() {
    class(GH435_PARENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("test")
                .protected()
                .attribute("Field", named! { r#type: "int" }),
        )
        .declare();
    class(GH435_CHILD)
        .extends(GH435_PARENT)
        .attribute("Document", named! {})
        .property(
            property("test")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH435Test",
    ..TestClass::BASE
};

#[test]
fn testOverridingFieldsType() {
    run(&TEST, "testOverridingFieldsType", |this| {
        let parent = this.dm().call("getClassMetadata", args![GH435_PARENT])?;

        assert_array_has_key("id", parent.get("fieldMappings")?.at("id")?);
        assert_true(parent.get("fieldMappings")?.at("id")?.at("id")?);
        assert_equals("id", parent.get("fieldMappings")?.at("id")?.at("type")?);
        assert_equals("int", parent.get("fieldMappings")?.at("test")?.at("type")?);

        let child = this.dm().call("getClassMetadata", args![GH435_CHILD])?;

        assert_equals(
            "string",
            child.get("fieldMappings")?.at("test")?.at("type")?,
        );
        Ok(())
    });
}

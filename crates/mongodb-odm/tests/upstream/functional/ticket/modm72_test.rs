//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM72Test.php

use crate::php::*;

const MODM72_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM72User";

/// The classes of the file.
pub fn declare() {
    class(MODM72_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute(
            "Field",
            named! { r#type: "string", options: array! { "test" => "test" } },
        ))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM72Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let class_value = this.dm().call("getClassMetadata", args![MODM72_USER])?;
        assert_equals(
            array! { "test" => "test" },
            class_value
                .get("fieldMappings")?
                .at("name")?
                .at("options")?,
        );
        Ok(())
    });
}

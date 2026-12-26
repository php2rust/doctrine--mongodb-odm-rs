//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReadOnlyPropertiesTest.php

use crate::php::{test_case as base, *};

const READ_ONLY_PROPERTIES: &str = "Tests\\Functional\\ReadOnlyProperties";

/// The classes of the file.
pub fn declare() {
    class(READ_ONLY_PROPERTIES)
        .attribute("Document", named! {})
        .property(
            typed_property("id", "string")
                .readonly()
                .attribute("Id", named! {}),
        )
        .property(
            typed_property("name", "string")
                .readonly()
                .attribute("Field", named! {}),
        )
        .property(
            typed_property("onlyRead", "?Tests\\Functional\\ReadOnlyProperties").attribute(
                "ReferenceOne",
                named! { targetDocument: READ_ONLY_PROPERTIES },
            ),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Tests\\Functional\\ReadOnlyPropertiesTest",
    ..TestClass::BASE
};

#[test]
fn testReadOnlyDocument() {
    run(&TEST, "testReadOnlyDocument", |this| {
        let configuration = this.dm().call("getConfiguration", &[])?;
        if !configuration
            .call("isNativeLazyObjectEnabled", &[])?
            .is_truthy()
            && !configuration
                .call("isLazyGhostObjectEnabled", &[])?
                .is_truthy()
        {
            base::markTestSkipped(
                this,
                args![
                    "Read-only properties are not supported by the legacy Proxy Manager. https://github.com/FriendsOfPHP/proxy-manager-lts/issues/26"
                ],
            )?;
        }

        let mut document = new(READ_ONLY_PROPERTIES, args!["Test Name"])?;
        document.set("onlyRead", new(READ_ONLY_PROPERTIES, args!["Nested Name"])?)?;
        this.dm().call("persist", args![document])?;
        this.dm()
            .call("persist", args![document.get("onlyRead")?])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![READ_ONLY_PROPERTIES])?
            .call("find", args![document.get("id")?])?;
        assert_equals("Test Name", document.get("name")?);
        assert_equals("Nested Name", document.get("onlyRead")?.get("name")?);
        Ok(())
    });
}

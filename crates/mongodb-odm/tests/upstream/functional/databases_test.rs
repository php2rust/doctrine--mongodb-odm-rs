//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/DatabasesTest.php

use crate::php::{test_case as base, *};

const TEST_CUSTOM_DATABASE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TestCustomDatabase";
const TEST_DEFAULT_DATABASE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TestDefaultDatabase";

/// The classes of the file.
pub fn declare() {
    class(TEST_CUSTOM_DATABASE)
        .attribute("Document", named! { db: "test_custom" })
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
    class(TEST_DEFAULT_DATABASE)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DatabasesTest",
    configuration: getConfiguration,
    ..TestClass::BASE
};

#[test]
fn testCustomDatabase() {
    run(&TEST, "testCustomDatabase", |this| {
        assert_equals(
            "test_custom",
            this.dm()
                .call("getDocumentDatabase", args![TEST_CUSTOM_DATABASE])?
                .call("getDatabaseName", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testDefaultDatabase() {
    run(&TEST, "testDefaultDatabase", |this| {
        assert_equals(
            "test_default",
            this.dm()
                .call("getDocumentDatabase", args![TEST_DEFAULT_DATABASE])?
                .call("getDatabaseName", &[])?,
        );
        Ok(())
    });
}

fn getConfiguration(this: &Case, _: &[Value]) -> R {
    let config = base::getConfiguration(this, &[])?;

    config.call("setDefaultDB", args!["test_default"])?;

    Ok(config.clone())
}

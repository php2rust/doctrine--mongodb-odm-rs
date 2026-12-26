//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/PropertyHooksTest.php

use crate::php::{test_case as base, *};

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\PropertyHooksTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    if this
        .dm()
        .call("getConfiguration", &[])?
        .call("isNativeLazyObjectEnabled", &[])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }

    base::markTestSkipped(
        this,
        args!["Property hooks require native lazy objects to be enabled."],
    )?;
    Ok(Value::Null)
}

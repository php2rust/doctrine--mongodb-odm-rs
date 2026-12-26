//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/Console/Command/AbstractCommandTestCase.php

use crate::php::{test_case as base, *};

const HELPER_SET: &str = "Symfony\\Component\\Console\\Helper\\HelperSet";
const DOCUMENT_MANAGER_HELPER: &str =
    "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Helper\\DocumentManagerHelper";
const APPLICATION: &str = "Symfony\\Component\\Console\\Application";

pub fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    let helper_set = new(
        HELPER_SET,
        args![array! { "dm" => new(DOCUMENT_MANAGER_HELPER, args![this.dm()])? }],
    )?;
    let application = new(APPLICATION, args!["Doctrine MongoDB ODM"])?;
    application.call("setHelperSet", args![helper_set])?;
    this.set("application", &application)?;
    Ok(Value::Null)
}

pub fn tearDown(this: &Case, _: &[Value]) -> R {
    base::tearDown(this, &[])?;

    this.set("application", Value::Null)?;
    Ok(Value::Null)
}

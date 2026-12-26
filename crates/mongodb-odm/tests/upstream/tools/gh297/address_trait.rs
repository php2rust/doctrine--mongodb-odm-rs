//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/GH297/AddressTrait.php

use crate::php::*;

pub fn getAddress(this: &Case, _: &[Value]) -> R {
    this.get("address")
}

pub fn setAddress(this: &Case, a: &[Value]) -> R {
    let address = param(a, 0);
    this.set("address", &address)?;
    Ok(Value::Null)
}

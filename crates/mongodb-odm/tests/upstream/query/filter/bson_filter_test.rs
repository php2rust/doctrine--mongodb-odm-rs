//! Upstream: doctrine/mongodb-odm tests/Tests/Query/Filter/BsonFilterTest.php

use crate::php::*;

const FILTER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Query\\Filter\\Filter";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Query\\Filter\\BsonFilterTest",
    ..TestClass::BASE
};

#[test]
fn testGetParameterInvalidArgument() {
    run(&TEST, "testGetParameterInvalidArgument", |this| {
        let filter = new(FILTER, args![this.dm()])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
            filter.call("getParameter", args!["doesnotexist"])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testSetParameter() {
    run(&TEST, "testSetParameter", |this| {
        let filter = new(FILTER, args![this.dm()])?;
        filter.call("setParameter", args!["username", "Tim"])?;
        assert_equals("Tim", filter.call("getParameter", args!["username"])?);
        Ok(())
    });
}

#[test]
fn testGetNullParameter() {
    run(&TEST, "testGetNullParameter", |this| {
        let filter = new(FILTER, args![this.dm()])?;
        filter.call("setParameter", args!["foo", Value::Null])?;
        assert_null(filter.call("getParameter", args!["foo"])?);
        Ok(())
    });
}

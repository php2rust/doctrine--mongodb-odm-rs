//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/PropertyAccessors/RawValuePropertyAccessorTest.php

use crate::php::*;

const USER: &str = "Documents84\\PropertyHooks\\User";
const REFLECTION_OBJECT: &str = "ReflectionObject";
const RAW_VALUE_PROPERTY_ACCESSOR: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\RawValuePropertyAccessor";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\RawValuePropertyAccessorTest",
    ..TestClass::BASE
};

#[test]
fn testSetGetValue() {
    run(&TEST, "testSetGetValue", |_| {
        let object = new(USER, &[])?;
        let reflection = new(REFLECTION_OBJECT, args![object])?;
        let accessor_first = call_static(
            RAW_VALUE_PROPERTY_ACCESSOR,
            "fromReflectionProperty",
            args![reflection.call("getProperty", args!["first"])?],
        )?;
        let accessor_last = call_static(
            RAW_VALUE_PROPERTY_ACCESSOR,
            "fromReflectionProperty",
            args![reflection.call("getProperty", args!["last"])?],
        )?;

        accessor_first.call("setValue", args![object, "Benjamin"])?;
        accessor_last.call("setValue", args![object, "Eberlei"])?;

        assert_equals("Benjamin Eberlei", object.get("fullName")?);
        assert_equals("Benjamin", accessor_first.call("getValue", args![object])?);
        assert_equals("Eberlei", accessor_last.call("getValue", args![object])?);

        accessor_first.call("setValue", args![object, ""])?;
        accessor_last.call("setValue", args![object, ""])?;

        assert_equals("", trim(args![object.get("fullName")?])?);
        Ok(())
    });
}

#[test]
fn testSetGetValueWithLanguage() {
    run(&TEST, "testSetGetValueWithLanguage", |_| {
        let object = new(USER, &[])?;
        let reflection = new(REFLECTION_OBJECT, args![object])?;
        let accessor = call_static(
            RAW_VALUE_PROPERTY_ACCESSOR,
            "fromReflectionProperty",
            args![reflection.call("getProperty", args!["language"])?],
        )?;

        accessor.call("setValue", args![object, "en"])?;

        assert_equals("EN", object.get("language")?);
        assert_equals("en", accessor.call("getValue", args![object])?);

        accessor.call("setValue", args![object, "EN"])?;

        assert_equals("EN", object.get("language")?);
        assert_equals("EN", accessor.call("getValue", args![object])?);
        Ok(())
    });
}

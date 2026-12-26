//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/PropertyAccessors/TypedNoDefaultPropertyAccessorTest.php

use crate::php::*;

const PROPERTY_ACCESSOR_FACTORY: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\PropertyAccessorFactory";
const TYPED_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\TypedClass";
const TYPED_NO_DEFAULT_PROPERTY_ACCESSOR: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\TypedNoDefaultPropertyAccessor";

/// The classes of the file.
pub fn declare() {
    class(TYPED_CLASS)
        .property(typed_property("property", "int"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\TypedNoDefaultPropertyAccessorTest",
    ..TestClass::BASE
};

#[test]
fn testSetValueWithoutDefault() {
    run(&TEST, "testSetValueWithoutDefault", |_| {
        let accessor = call_static(
            PROPERTY_ACCESSOR_FACTORY,
            "createPropertyAccessor",
            args![TYPED_CLASS, "property"],
        )?;

        assert_instance_of(TYPED_NO_DEFAULT_PROPERTY_ACCESSOR, &accessor);

        let object = new(TYPED_CLASS, &[])?;
        accessor.call("setValue", args![object, 42])?;
        assert_equals(42, accessor.call("getValue", args![object])?);
        Ok(())
    });
}

#[test]
fn testSetNullWithoutDefault() {
    run(&TEST, "testSetNullWithoutDefault", |_| {
        let accessor = call_static(
            PROPERTY_ACCESSOR_FACTORY,
            "createPropertyAccessor",
            args![TYPED_CLASS, "property"],
        )?;

        let object = new(TYPED_CLASS, &[])?;
        accessor.call("setValue", args![object, Value::Null])?;
        assert_null(accessor.call("getValue", args![object])?);

        accessor.call("setValue", args![object, 42])?;
        assert_equals(42, accessor.call("getValue", args![object])?);

        accessor.call("setValue", args![object, Value::Null])?;
        assert_null(accessor.call("getValue", args![object])?);
        Ok(())
    });
}

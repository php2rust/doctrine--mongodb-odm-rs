//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/PropertyAccessors/ObjectCastPropertyAccessorTest.php

use crate::php::*;

const OBJECT_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ObjectClass";
const OBJECT_CAST_PROPERTY_ACCESSOR: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\ObjectCastPropertyAccessor";
const OBJECT_CLASS_INTERNAL_PROXY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ObjectClassInternalProxy";
const INTERNAL_PROXY: &str = "Doctrine\\ODM\\MongoDB\\Proxy\\InternalProxy";

/// The classes of the file.
pub fn declare() {
    class(OBJECT_CLASS)
        .property(property("property"))
        .property(property("property2").private())
        .method("getProperty2", |this, _| this.get("property2"))
        .declare();

    // @implements InternalProxy<object>
    class(OBJECT_CLASS_INTERNAL_PROXY)
        .implements(INTERNAL_PROXY)
        .property(property("property"))
        .property(typed_property("isInitialized", "bool").default(false))
        .property(typed_property("counter", "int").default(0))
        .method("__setInitialized", |this, a| {
            let initialized = param(a, 0);
            this.set("isInitialized", &initialized)?;
            this.set("counter", ops::add(&this.get("counter")?, &Value::Int(1))?)?;
            Ok(Value::Null)
        })
        .method("__load", |_, _| Ok(Value::Null))
        // Returns whether this proxy is initialized or not.
        .method("__isInitialized", |this, _| this.get("isInitialized"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ObjectCastPropertyAccessorTest",
    ..TestClass::BASE
};

#[test]
fn testSetGetPublicPropertyValue() {
    run(&TEST, "testSetGetPublicPropertyValue", |_| {
        let object = new(OBJECT_CLASS, &[])?;
        let accessor = call_static(
            OBJECT_CAST_PROPERTY_ACCESSOR,
            "fromNames",
            args![OBJECT_CLASS, "property"],
        )?;

        accessor.call("setValue", args![object, "value"])?;

        assert_equals(object.get("property")?, "value");
        assert_equals("value", accessor.call("getValue", args![object])?);
        Ok(())
    });
}

#[test]
fn testSetGetPrivatePropertyValue() {
    run(&TEST, "testSetGetPrivatePropertyValue", |_| {
        let object = new(OBJECT_CLASS, &[])?;
        let accessor = call_static(
            OBJECT_CAST_PROPERTY_ACCESSOR,
            "fromNames",
            args![OBJECT_CLASS, "property2"],
        )?;

        accessor.call("setValue", args![object, "value"])?;

        assert_equals(object.call("getProperty2", &[])?, "value");
        assert_equals("value", accessor.call("getValue", args![object])?);
        Ok(())
    });
}

#[test]
fn testSetGetInternalProxyValue() {
    run(&TEST, "testSetGetInternalProxyValue", |_| {
        let object = new(OBJECT_CLASS_INTERNAL_PROXY, &[])?;
        let accessor = call_static(
            OBJECT_CAST_PROPERTY_ACCESSOR,
            "fromNames",
            args![OBJECT_CLASS_INTERNAL_PROXY, "property"],
        )?;

        accessor.call("setValue", args![object, "value"])?;

        assert_equals(object.get("property")?, "value");
        assert_equals("value", accessor.call("getValue", args![object])?);
        assert_false(object.get("isInitialized")?);
        assert_equals(2, object.get("counter")?);
        Ok(())
    });
}

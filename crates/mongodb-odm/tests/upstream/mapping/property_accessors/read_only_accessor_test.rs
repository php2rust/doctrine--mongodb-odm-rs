//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/PropertyAccessors/ReadOnlyAccessorTest.php

use crate::php::*;

const READ_ONLY_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyClass";
const PROPERTY_ACCESSOR_FACTORY: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\PropertyAccessorFactory";
const READONLY_ACCESSOR: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\ReadonlyAccessor";
const LOGIC_EXCEPTION: &str = "LogicException";
const READ_ONLY_OBJECT_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyObjectClass";
const READ_ONLY_VALUE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyValue";
const READ_ONLY_OTHER_VALUE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyOtherValue";

/// The classes of the file.
pub fn declare() {
    class(READ_ONLY_VALUE)
        .property(typed_property("value", "string"))
        .method("__construct", |this, a| {
            let value = param(a, 0);
            this.set("value", &value)?;

            Ok(Value::Null)
        })
        .declare();
    class(READ_ONLY_OTHER_VALUE)
        .extends(READ_ONLY_VALUE)
        .declare();
    class(READ_ONLY_OBJECT_CLASS)
        .property(
            typed_property(
                "property",
                "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyValue",
            )
            .readonly(),
        )
        .declare();
    class(READ_ONLY_CLASS)
        .property(typed_property("property", "int").readonly())
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyAccessorTest",
    ..TestClass::BASE
};

#[test]
fn testReadOnlyProperty() {
    run(&TEST, "testReadOnlyProperty", |_| {
        let object = new(READ_ONLY_CLASS, &[])?;
        let accessor = call_static(
            PROPERTY_ACCESSOR_FACTORY,
            "createPropertyAccessor",
            args![READ_ONLY_CLASS, "property"],
        )?;

        assert_instance_of(READONLY_ACCESSOR, &accessor);

        accessor.call("setValue", args![object, 1])?;

        assert_equals(object.get("property")?, 1);
        assert_equals(1, accessor.call("getValue", args![object])?);
        Ok(())
    });
}

#[test]
fn testReadOnlyPropertyOnlyOnce() {
    run(&TEST, "testReadOnlyPropertyOnlyOnce", |_| {
        let object = new(READ_ONLY_CLASS, &[])?;
        let accessor = call_static(
            PROPERTY_ACCESSOR_FACTORY,
            "createPropertyAccessor",
            args![READ_ONLY_CLASS, "property"],
        )?;

        assert_instance_of(READONLY_ACCESSOR, &accessor);

        accessor.call("setValue", args![object, 1])?;
        expect_exception(LOGIC_EXCEPTION).thrown_by(|| {
            accessor.call("setValue", args![object, 2])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testReadOnlyObjectPropertyAcceptsEqualValue() {
    run(&TEST, "testReadOnlyObjectPropertyAcceptsEqualValue", |_| {
        let object = new(READ_ONLY_OBJECT_CLASS, &[])?;
        let accessor = call_static(
            PROPERTY_ACCESSOR_FACTORY,
            "createPropertyAccessor",
            args![READ_ONLY_OBJECT_CLASS, "property"],
        )?;

        accessor.call("setValue", args![object, new(READ_ONLY_VALUE, args!["a"])?])?;
        accessor.call("setValue", args![object, new(READ_ONLY_VALUE, args!["a"])?])?;

        assert_equals(new(READ_ONLY_VALUE, args!["a"])?, object.get("property")?);
        Ok(())
    });
}

#[test]
fn testReadOnlyObjectPropertyRejectsDifferentValue() {
    run(
        &TEST,
        "testReadOnlyObjectPropertyRejectsDifferentValue",
        |_| {
            let object = new(READ_ONLY_OBJECT_CLASS, &[])?;
            let accessor = call_static(
                PROPERTY_ACCESSOR_FACTORY,
                "createPropertyAccessor",
                args![READ_ONLY_OBJECT_CLASS, "property"],
            )?;

            accessor.call("setValue", args![object, new(READ_ONLY_VALUE, args!["a"])?])?;
            expect_exception(LOGIC_EXCEPTION).thrown_by(|| {
                accessor.call("setValue", args![object, new(READ_ONLY_VALUE, args!["b"])?])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testReadOnlyObjectPropertyRejectsDifferentType() {
    run(
        &TEST,
        "testReadOnlyObjectPropertyRejectsDifferentType",
        |_| {
            let object = new(READ_ONLY_OBJECT_CLASS, &[])?;
            let accessor = call_static(
                PROPERTY_ACCESSOR_FACTORY,
                "createPropertyAccessor",
                args![READ_ONLY_OBJECT_CLASS, "property"],
            )?;

            accessor.call("setValue", args![object, new(READ_ONLY_VALUE, args!["a"])?])?;
            expect_exception(LOGIC_EXCEPTION).thrown_by(|| {
                accessor.call(
                    "setValue",
                    args![object, new(READ_ONLY_OTHER_VALUE, args!["a"])?],
                )?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

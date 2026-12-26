//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/PropertyAccessors/EnumPropertyAccessorTest.php

use crate::php::*;

const ENUM_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\EnumClass";
const PROPERTY_ACCESSOR_FACTORY: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\PropertyAccessorFactory";
const ENUM_PROPERTY_ACCESSOR: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\EnumPropertyAccessor";
const ENUM_TYPE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\EnumType";

/// The classes of the file.
pub fn declare() {
    class(ENUM_CLASS)
        .property(typed_property(
            "enum",
            "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\EnumType",
        ))
        .property(typed_property("enumList", "array"))
        .declare();
    enumeration(
        ENUM_TYPE,
        &[
            ("A", "a".to_value()),
            ("B", "b".to_value()),
            ("C", "c".to_value()),
        ],
    );
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\EnumPropertyAccessorTest",
    ..TestClass::BASE
};

#[test]
fn testEnumSetEnumGetValue() {
    run(&TEST, "testEnumSetEnumGetValue", |_| {
        let object = new(ENUM_CLASS, &[])?;
        let mut accessor = call_static(
            PROPERTY_ACCESSOR_FACTORY,
            "createPropertyAccessor",
            args![ENUM_CLASS, "enum"],
        )?;

        accessor = new(ENUM_PROPERTY_ACCESSOR, args![accessor, ENUM_TYPE])?;

        accessor.call("setValue", args![object, enum_case(ENUM_TYPE, "A")])?;

        assert_equals(object.get("enum")?, enum_case(ENUM_TYPE, "A"));
        assert_equals(
            enum_case(ENUM_TYPE, "A").get("value")?,
            accessor.call("getValue", args![object])?,
        );
        Ok(())
    });
}

#[test]
fn testEnumSetDatabaseGetValue() {
    run(&TEST, "testEnumSetDatabaseGetValue", |_| {
        let object = new(ENUM_CLASS, &[])?;
        let mut accessor = call_static(
            PROPERTY_ACCESSOR_FACTORY,
            "createPropertyAccessor",
            args![ENUM_CLASS, "enum"],
        )?;

        accessor = new(ENUM_PROPERTY_ACCESSOR, args![accessor, ENUM_TYPE])?;

        accessor.call(
            "setValue",
            args![object, enum_case(ENUM_TYPE, "A").get("value")?],
        )?;

        assert_equals(object.get("enum")?, enum_case(ENUM_TYPE, "A"));
        assert_equals(
            enum_case(ENUM_TYPE, "A").get("value")?,
            accessor.call("getValue", args![object])?,
        );
        Ok(())
    });
}

#[test]
fn testEnumSetDatabaseArrayGetValue() {
    run(&TEST, "testEnumSetDatabaseArrayGetValue", |_| {
        let mut values = Value::Null;
        let object = new(ENUM_CLASS, &[])?;
        let mut accessor = call_static(
            PROPERTY_ACCESSOR_FACTORY,
            "createPropertyAccessor",
            args![ENUM_CLASS, "enumList"],
        )?;

        accessor = new(ENUM_PROPERTY_ACCESSOR, args![accessor, ENUM_TYPE])?;

        accessor.call(
            "setValue",
            args![object, {
                values = array![
                    enum_case(ENUM_TYPE, "A").get("value")?,
                    enum_case(ENUM_TYPE, "B").get("value")?,
                    enum_case(ENUM_TYPE, "C").get("value")?
                ];
                values.clone()
            }],
        )?;

        assert_equals(
            object.get("enumList")?,
            array![
                enum_case(ENUM_TYPE, "A"),
                enum_case(ENUM_TYPE, "B"),
                enum_case(ENUM_TYPE, "C")
            ],
        );
        assert_equals(&values, accessor.call("getValue", args![object])?);
        Ok(())
    });
}

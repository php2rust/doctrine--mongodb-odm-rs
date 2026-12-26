//! Upstream: doctrine/mongodb-odm tests/Tests/Types/IdTypeTest.php

use crate::php::*;

const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Types\\IdTypeTest",
    ..TestClass::PLAIN
};

#[test]
fn testConvertToDatabaseValue() {
    run(&TEST, "testConvertToDatabaseValue", |_| {
        let identifier = new(OBJECT_ID, &[])?;
        let type_value = call_static(TYPE, "getType", args!["id"])?;

        assert_null(type_value.call("convertToDatabaseValue", args![Value::Null])?);
        assert_same(
            &identifier,
            type_value.call("convertToDatabaseValue", args![identifier])?,
        );
        assert_equals(
            &identifier,
            type_value.call("convertToDatabaseValue", args![text(&identifier)])?,
        );
        Ok(())
    });
}

#[test]
fn testConvertToDatabaseValueShouldGenerateObjectIds() {
    run_with(
        &TEST,
        "testConvertToDatabaseValueShouldGenerateObjectIds",
        &[provideInvalidObjectIdConstructorArguments],
        |_, a| {
            let value = param(a, 0);
            let type_value = call_static(TYPE, "getType", args!["id"])?;

            assert_instance_of(
                OBJECT_ID,
                type_value.call("convertToDatabaseValue", args![value])?,
            );
            Ok(())
        },
    );
}

fn provideInvalidObjectIdConstructorArguments(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "integer" => array![1], "float" => array![3.14], "string" => array!["string"], "bool" => array![true] },
    )
}

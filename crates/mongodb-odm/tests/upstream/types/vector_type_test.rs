//! Upstream: doctrine/mongodb-odm tests/Tests/Types/VectorTypeTest.php

use crate::php::*;

const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const VECTOR_TYPE: &str = "MongoDB\\BSON\\VectorType";
const TYPE_VECTOR_FLOAT32: &str = "vector_float32";
const TYPE_VECTOR_INT8: &str = "vector_int8";
const TYPE_VECTOR_PACKED_BIT: &str = "vector_packed_bit";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const BINARY_TYPE_GENERIC: i64 = 0;

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Types\\VectorTypeTest",
    ..TestClass::PLAIN
};

#[test]
fn testConvertToDatabaseValue() {
    run_with(
        &TEST,
        "testConvertToDatabaseValue",
        &[providePhpVectors],
        |this, a| {
            let name = param(a, 0);
            let value = param(a, 1);
            let expected_value = param(a, 2);
            assertSameTypeAndValue(
                this,
                args![
                    expected_value,
                    call_static(TYPE, "getType", args![name])?
                        .call("convertToDatabaseValue", args![value])?
                ],
            )?;
            Ok(())
        },
    );
}

fn providePhpVectors(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    let mut array_value = array![1.0, 2.0, 3.0, 4.0];
    let mut binary = call_static(
        BINARY,
        "fromVector",
        args![array_value, enum_case(VECTOR_TYPE, "Float32")],
    )?;

    yielded.value(array![TYPE_VECTOR_FLOAT32, Value::Null, Value::Null]);
    yielded.value(array![TYPE_VECTOR_FLOAT32, array_value, binary]);
    yielded.value(array![TYPE_VECTOR_FLOAT32, binary, binary]);

    array_value = array![1, 2, 3, 4];
    binary = call_static(
        BINARY,
        "fromVector",
        args![array_value, enum_case(VECTOR_TYPE, "Int8")],
    )?;

    yielded.value(array![TYPE_VECTOR_INT8, Value::Null, Value::Null]);
    yielded.value(array![TYPE_VECTOR_INT8, array_value, binary]);
    yielded.value(array![TYPE_VECTOR_INT8, binary, binary]);

    array_value = array![true, false, 0, 1];
    binary = call_static(
        BINARY,
        "fromVector",
        args![array_value, enum_case(VECTOR_TYPE, "PackedBit")],
    )?;

    yielded.value(array![TYPE_VECTOR_PACKED_BIT, Value::Null, Value::Null]);
    yielded.value(array![TYPE_VECTOR_PACKED_BIT, array_value, binary]);
    yielded.value(array![TYPE_VECTOR_PACKED_BIT, binary, binary]);
    Ok(yielded.finish())
}

#[test]
fn testConvertToPHPValue() {
    run_with(
        &TEST,
        "testConvertToPHPValue",
        &[provideDatabaseVectors],
        |_, a| {
            let name = param(a, 0);
            let value = param(a, 1);
            let expected_value = param(a, 2);
            assert_equals(
                &expected_value,
                call_static(TYPE, "getType", args![name])?
                    .call("convertToPHPValue", args![value])?,
            );
            Ok(())
        },
    );
}

fn provideDatabaseVectors(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    let mut array_value = array![1.0, 2.0, 3.0, 4.0];
    let mut binary = call_static(
        BINARY,
        "fromVector",
        args![array_value, enum_case(VECTOR_TYPE, "Float32")],
    )?;

    yielded.value(array![TYPE_VECTOR_FLOAT32, Value::Null, Value::Null]);
    yielded.value(array![TYPE_VECTOR_FLOAT32, array_value, array_value]);
    yielded.value(array![TYPE_VECTOR_FLOAT32, binary, array_value]);

    array_value = array![1, 2, 3, 4];
    binary = call_static(
        BINARY,
        "fromVector",
        args![array_value, enum_case(VECTOR_TYPE, "Int8")],
    )?;

    yielded.value(array![TYPE_VECTOR_INT8, Value::Null, Value::Null]);
    yielded.value(array![TYPE_VECTOR_INT8, array_value, array_value]);
    yielded.value(array![TYPE_VECTOR_INT8, binary, array_value]);

    array_value = array![true, false, 0, 1];
    binary = call_static(
        BINARY,
        "fromVector",
        args![array_value, enum_case(VECTOR_TYPE, "PackedBit")],
    )?;

    yielded.value(array![TYPE_VECTOR_PACKED_BIT, Value::Null, Value::Null]);
    yielded.value(array![TYPE_VECTOR_PACKED_BIT, array_value, array_value]);
    yielded.value(array![TYPE_VECTOR_PACKED_BIT, binary, array_value]);
    Ok(yielded.finish())
}

#[test]
fn testConvertToPHPValueException() {
    run_with(
        &TEST,
        "testConvertToPHPValueException",
        &[provideDatabaseValueException],
        |_, a| {
            let value = param(a, 0);
            let message = param(a, 1);
            let type_value = call_static(TYPE, "getType", args![TYPE_VECTOR_FLOAT32])?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION)
                .message(&message)
                .thrown_by(|| {
                    type_value.call("convertToDatabaseValue", args![value])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

fn provideDatabaseValueException(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.value(array!["invalid", "Invalid data type string received for vector field, expected null, array or MongoDB\\BSON\\Binary"]);
    yielded.value(array![
        new(
            BINARY,
            args![b"\x03\x00\x01\x02\x03".to_vec(), BINARY_TYPE_GENERIC]
        )?,
        "Invalid binary data of type 0 received for vector field"
    ]);
    yielded.value(array![call_static(BINARY, "fromVector", args![array![1, 2, 3], enum_case(VECTOR_TYPE, "Int8")])?, "Invalid binary vector data of vector type Int8 received for vector field, expected vector type Float32"]);
    Ok(yielded.finish())
}

#[test]
fn testConvertToDatabaseValueException() {
    run_with(
        &TEST,
        "testConvertToDatabaseValueException",
        &[providePHPValueException],
        |_, a| {
            let value = param(a, 0);
            let message = param(a, 1);
            let type_value = call_static(TYPE, "getType", args![TYPE_VECTOR_FLOAT32])?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION)
                .message(&message)
                .thrown_by(|| {
                    type_value.call("convertToPHPValue", args![value])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

fn providePHPValueException(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.value(array![
        "invalid",
        r#"Invalid data of type "string" received for vector field"#
    ]);
    yielded.value(array![
        new(
            BINARY,
            args![b"\x03\x00\x01\x02\x03".to_vec(), BINARY_TYPE_GENERIC]
        )?,
        "Invalid binary data of type 0 received for vector field"
    ]);
    yielded.value(array![call_static(BINARY, "fromVector", args![array![1, 2, 3], enum_case(VECTOR_TYPE, "Int8")])?, "Invalid binary vector data of vector type Int8 received for vector field, expected vector type Float32"]);
    Ok(yielded.finish())
}

fn assertSameTypeAndValue(_: &Case, a: &[Value]) -> R {
    let expected = param(a, 0);
    let actual = param(a, 1);
    assert_same(
        get_debug_type(args![expected])?,
        get_debug_type(args![actual])?,
    );
    assert_equals(&expected, &actual);
    Ok(Value::Null)
}

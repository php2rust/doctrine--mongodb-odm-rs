//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/BinDataTest.php

use crate::php::*;

const BIN_DATA_TEST_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\BinDataTestUser";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const BINARY_TYPE_GENERIC: i64 = 0;
const BINARY_TYPE_FUNCTION: i64 = 1;
const BINARY_TYPE_OLD_BINARY: i64 = 2;
const BINARY_TYPE_OLD_UUID: i64 = 3;
const BINARY_TYPE_UUID: i64 = 4;
const BINARY_TYPE_MD5: i64 = 5;
const BINARY_TYPE_USER_DEFINED: i64 = 128;

/// The classes of the file.
pub fn declare() {
    class(BIN_DATA_TEST_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("bin").attribute("Field", named! { r#type: "bin" }))
        .property(property("binFunc").attribute("Field", named! { r#type: "bin_func" }))
        .property(property("binByteArray").attribute("Field", named! { r#type: "bin_bytearray" }))
        .property(property("binUUID").attribute("Field", named! { r#type: "bin_uuid" }))
        .property(
            property("binUUIDRFC4122").attribute("Field", named! { r#type: "bin_uuid_rfc4122" }),
        )
        .property(property("binMD5").attribute("Field", named! { r#type: "bin_md5" }))
        .property(property("binCustom").attribute("Field", named! { r#type: "bin_custom" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\BinDataTest",
    ..TestClass::BASE
};

#[test]
fn testBinData() {
    run_with(&TEST, "testBinData", &[provideData], |this, a| {
        let field = param(a, 0);
        let data = param(a, 1);
        let type_value = param(a, 2);
        let test = new(BIN_DATA_TEST_USER, &[])?;
        test.set(&text(&field), &data)?;
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;

        let check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![test])?])?
            .call("findOne", args![array![]])?;
        assert_instance_of(BINARY, check.at(&field)?);
        assert_equals(&type_value, check.at(&field)?.call("getType", &[])?);
        assert_equals(&data, check.at(&field)?.call("getData", &[])?);
        Ok(())
    });
}

fn provideData(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array!["bin", "test", BINARY_TYPE_GENERIC],
        array!["binFunc", "test", BINARY_TYPE_FUNCTION],
        array!["binByteArray", "test", BINARY_TYPE_OLD_BINARY],
        array!["binUUID", "testtesttesttest", BINARY_TYPE_OLD_UUID],
        array!["binUUIDRFC4122", "1234567890ABCDEF", BINARY_TYPE_UUID],
        array!["binMD5", "test", BINARY_TYPE_MD5],
        array!["binCustom", "test", BINARY_TYPE_USER_DEFINED]
    ])
}

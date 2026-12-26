//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/RawTypeTest.php

use crate::php::*;

const RAW_TYPE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\RawType";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";

/// The classes of the file.
pub fn declare() {
    class(RAW_TYPE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("raw").attribute("Field", named! { r#type: "raw" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\RawTypeTest",
    ..TestClass::BASE
};

#[test]
fn testRawType() {
    run_with(&TEST, "testRawType", &[getTestRawTypeData], |this, a| {
        let value = param(a, 0);
        let test = new(RAW_TYPE, &[])?;
        test.set("raw", &value)?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;

        let result = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![test])?])?
            .call(
                "findOne",
                args![array! { "_id" => new(OBJECT_ID, args![test.get("id")?])? }],
            )?;
        assert_equals(&value, result.at("raw")?);
        Ok(())
    });
}

fn getTestRawTypeData(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array!["test"],
        array![1],
        array![0],
        array![array! { "test" => "test" }],
        array![new(UTC_DATE_TIME, &[])?],
        array![true],
        array![array! { "date" => new(UTC_DATE_TIME, &[])? }],
        array![new(OBJECT_ID, &[])?]
    ])
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/EncryptQueryTest.php

use crate::php::*;

const ENCRYPT_QUERY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\EncryptQuery";
const ANNOTATIONS_ENCRYPT_QUERY: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\Annotations\\EncryptQuery";

const TEST: TestClass = TestClass {
    name: "Tests\\Mapping\\EncryptQueryTest",
    ..TestClass::PLAIN
};

#[test]
fn testAlias() {
    run(&TEST, "testAlias", |_| {
        assert_same(
            enum_case(ENCRYPT_QUERY, "Equality"),
            enum_case(ANNOTATIONS_ENCRYPT_QUERY, "Equality"),
        );
        assert_same(
            enum_case(ENCRYPT_QUERY, "Range"),
            enum_case(ANNOTATIONS_ENCRYPT_QUERY, "Range"),
        );
        Ok(())
    });
}

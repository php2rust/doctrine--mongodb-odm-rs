//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/XmlMappingQueryableEncryptionTest.php

use crate::php::*;
use crate::upstream::functional::queryable_encryption_test;

const XML_DRIVER: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\XmlDriver";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\XmlMappingQueryableEncryptionTest",
    metadata_driver: createMetadataDriverImpl,
    set_up: queryable_encryption_test::setUp,
    tear_down: queryable_encryption_test::tearDown,
    document_manager: queryable_encryption_test::createTestDocumentManager,
    ..TestClass::BASE
};

fn createMetadataDriverImpl(_: &Case, _: &[Value]) -> R {
    new(
        XML_DRIVER,
        args![format!(
            "{}/../Mapping/Driver/fixtures/xml",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/Tests/Functional"
            )
        )],
    )
}

#[test]
fn testCreateAndQueryEncryptedCollection() {
    run(&TEST, "testCreateAndQueryEncryptedCollection", |this| {
        queryable_encryption_test::testCreateAndQueryEncryptedCollection_value(this, &[])?;
        Ok(())
    });
}

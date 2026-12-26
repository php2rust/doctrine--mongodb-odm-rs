//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/UuidMappingTest.php

use crate::php::*;

const UUID_TEST_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UuidTestDocument";
const TYPE_UUID: &str = "uuid";
const UUID_V4: &str = "Symfony\\Component\\Uid\\UuidV4";

/// The classes of the file.
pub fn declare() {
    class(UUID_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(
            typed_property("id", "Symfony\\Component\\Uid\\UuidV4").attribute("Id", named! {}),
        )
        .property(
            typed_property("explicitlyTypedUuid", "?Symfony\\Component\\Uid\\UuidV4")
                .default(Value::Null)
                .attribute("Field", named! { r#type: TYPE_UUID }),
        )
        .property(
            typed_property("untypedUuid", "?Symfony\\Component\\Uid\\UuidV4")
                .default(Value::Null)
                .attribute("Field", named! {}),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UuidMappingTest",
    ..TestClass::BASE
};

#[test]
fn testIdHasUuidType() {
    run(&TEST, "testIdHasUuidType", |this| {
        let metadata = this
            .dm()
            .call("getClassMetadata", args![UUID_TEST_DOCUMENT])?;
        let id_mapping = metadata.call("getIdentifierMapping", &[])?;
        assert_same(TYPE_UUID, id_mapping.at("type")?);
        Ok(())
    });
}

#[test]
fn testExplicitValue() {
    run(&TEST, "testExplicitValue", |this| {
        let uuid = new(UUID_V4, &[])?;
        let document = new(UUID_TEST_DOCUMENT, &[])?;

        document.set("id", &uuid)?;
        document.set("explicitlyTypedUuid", &uuid)?;
        document.set("untypedUuid", &uuid)?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;

        let check = this
            .dm()
            .call("find", args![UUID_TEST_DOCUMENT, document.get("id")?])?;
        assert_instance_of(UUID_TEST_DOCUMENT, &check);
        assert_equals(&uuid, check.get("id")?);
        assert_equals(&uuid, check.get("explicitlyTypedUuid")?);
        assert_equals(&uuid, check.get("untypedUuid")?);
        Ok(())
    });
}

#[test]
fn testAutoGenerateIdV4() {
    run(&TEST, "testAutoGenerateIdV4", |this| {
        let document = new(UUID_TEST_DOCUMENT, &[])?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;

        let check = this
            .dm()
            .call("find", args![UUID_TEST_DOCUMENT, document.get("id")?])?;
        assert_instance_of(UUID_TEST_DOCUMENT, &check);
        assert_instance_of(UUID_V4, check.get("id")?);
        Ok(())
    });
}

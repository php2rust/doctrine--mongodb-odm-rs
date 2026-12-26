//! Upstream: doctrine/mongodb-odm tests/Tests/Events/OnClassMetadataNotFoundEventArgsTest.php

use crate::php::{mocks, *};

const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";
const ON_CLASS_METADATA_NOT_FOUND_EVENT_ARGS: &str =
    "Doctrine\\ODM\\MongoDB\\Event\\OnClassMetadataNotFoundEventArgs";
const STD_CLASS: &str = "stdClass";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Events\\OnClassMetadataNotFoundEventArgsTest",
    ..TestClass::PLAIN
};

#[test]
fn testEventArgsMutability() {
    run(&TEST, "testEventArgsMutability", |_| {
        let document_manager = mocks::create_mock(DOCUMENT_MANAGER);

        let args_value = new(
            ON_CLASS_METADATA_NOT_FOUND_EVENT_ARGS,
            args![STD_CLASS, document_manager],
        )?;

        assert_same(STD_CLASS, args_value.call("getClassName", &[])?);
        assert_same(&document_manager, args_value.call("getObjectManager", &[])?);

        assert_null(args_value.call("getFoundMetadata", &[])?);

        let metadata = mocks::create_mock(CLASS_METADATA);

        args_value.call("setFoundMetadata", args![metadata])?;

        assert_same(&metadata, args_value.call("getFoundMetadata", &[])?);

        args_value.call("setFoundMetadata", args![Value::Null])?;

        assert_null(args_value.call("getFoundMetadata", &[])?);
        Ok(())
    });
}

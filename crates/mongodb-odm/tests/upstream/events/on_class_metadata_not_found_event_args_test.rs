//! Upstream: doctrine/mongodb-odm tests/Tests/Events/OnClassMetadataNotFoundEventArgsTest.php

use crate::php::*;

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Events\\OnClassMetadataNotFoundEventArgsTest",
    ..TestClass::PLAIN
};

#[test]
fn testEventArgsMutability() {
    run(&TEST, "testEventArgsMutability", |_| {
        // Real objects in the place of upstream's mocks.
        let document_manager =
            call_static("Doctrine\\ODM\\MongoDB\\DocumentManager", "create", &[])?;
        let args_value = new(
            "Doctrine\\ODM\\MongoDB\\Event\\OnClassMetadataNotFoundEventArgs",
            args!["stdClass", document_manager],
        )?;
        assert_same("stdClass", args_value.call("getClassName", &[])?);
        assert_same(&document_manager, args_value.call("getObjectManager", &[])?);
        assert_null(args_value.call("getFoundMetadata", &[])?);
        let metadata = new(
            "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata",
            args!["stdClass"],
        )?;
        args_value.call("setFoundMetadata", args![metadata])?;
        assert_same(&metadata, args_value.call("getFoundMetadata", &[])?);
        args_value.call("setFoundMetadata", args![Value::Null])?;
        assert_null(args_value.call("getFoundMetadata", &[])?);
        Ok(())
    });
}

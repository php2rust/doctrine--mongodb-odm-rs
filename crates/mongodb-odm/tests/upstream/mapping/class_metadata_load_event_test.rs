//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/ClassMetadataLoadEventTest.php

use crate::php::*;

const EVENTS_LOADCLASSMETADATA: &str = "loadClassMetadata";
const LOAD_EVENT_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\LoadEventTestDocument";

/// The classes of the file.
pub fn declare() {
    class(LOAD_EVENT_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("about").private())
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataLoadEventTest",
    methods: &[("loadClassMetadata", loadClassMetadata)],
    ..TestClass::BASE
};

#[test]
fn testEvent() {
    run(&TEST, "testEvent", |this| {
        let metadata_factory = this.dm().call("getMetadataFactory", &[])?;
        let evm = this.dm().call("getEventManager", &[])?;
        evm.call("addEventListener", args![EVENTS_LOADCLASSMETADATA, this])?;
        let class_metadata =
            metadata_factory.call("getMetadataFor", args![LOAD_EVENT_TEST_DOCUMENT])?;
        assert_true(class_metadata.call("hasField", args!["about"])?);
        Ok(())
    });
}

fn loadClassMetadata(_: &Case, a: &[Value]) -> R {
    let event_args = param(a, 0);
    let class_metadata = event_args.call("getClassMetadata", &[])?;
    let field = array! { "fieldName" => "about", "type" => "string" };

    class_metadata.call("mapField", args![field])?;
    Ok(Value::Null)
}

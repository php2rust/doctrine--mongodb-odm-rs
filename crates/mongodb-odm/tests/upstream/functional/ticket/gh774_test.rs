//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH774Test.php

use crate::php::*;

const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const GH774_THREAD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH774Thread";
const XML_DRIVER: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\XmlDriver";
const GH774_ABSTRACT_THREAD: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH774AbstractThread";

/// The classes of the file.
pub fn declare() {
    class(GH774_ABSTRACT_THREAD)
        .is_abstract()
        .property(property("id"))
        .property(property("permalink"))
        .declare();
    class(GH774_THREAD).extends(GH774_ABSTRACT_THREAD).declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH774Test",
    metadata_driver: createMetadataDriverImpl,
    ..TestClass::BASE
};

#[test]
fn testUpsert() {
    run(&TEST, "testUpsert", |this| {
        let id = text(&new(OBJECT_ID, &[])?).to_value();

        let mut thread = new(GH774_THREAD, &[])?;
        thread.set("id", &id)?;
        thread.set("permalink", "test")?;

        this.dm().call("persist", args![thread])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        thread = this
            .dm()
            .call("find", args![get_class(args![thread])?, id])?;
        assert_not_null(&thread);
        assert_equals("test", thread.get("permalink")?);
        Ok(())
    });
}

fn createMetadataDriverImpl(_: &Case, _: &[Value]) -> R {
    new(
        XML_DRIVER,
        args![format!(
            "{}/GH774",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/Tests/Functional/Ticket"
            )
        )],
    )
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2910XmlTest.php

use crate::php::*;

const BIRD2910_XML: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Bird2910Xml";
const DOG2910_XML: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Dog2910Xml";
const XML_DRIVER: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\XmlDriver";
const ANIMAL2910_XML: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Animal2910Xml";

/// The classes of the file.
pub fn declare() {
    class(ANIMAL2910_XML)
        .property(typed_property("id", "string").private())
        .declare();
    class(BIRD2910_XML).extends(ANIMAL2910_XML).declare();
    class(DOG2910_XML).extends(ANIMAL2910_XML).declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2910XmlTest",
    metadata_driver: createMetadataDriverImpl,
    ..TestClass::BASE
};

#[test]
fn testBirdCollectionNameIsAnimals() {
    run(&TEST, "testBirdCollectionNameIsAnimals", |this| {
        assert_equals(
            "animals",
            this.dm()
                .call("getRepository", args![BIRD2910_XML])?
                .call("getClassMetadata", &[])?
                .call("getCollection", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testDogCollectionNameIsAnimals() {
    run(&TEST, "testDogCollectionNameIsAnimals", |this| {
        assert_equals(
            "animals",
            this.dm()
                .call("getRepository", args![DOG2910_XML])?
                .call("getClassMetadata", &[])?
                .call("getCollection", &[])?,
        );
        Ok(())
    });
}

fn createMetadataDriverImpl(_: &Case, _: &[Value]) -> R {
    new(
        XML_DRIVER,
        args![format!(
            "{}/GH2910Xml",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/Tests/Functional/Ticket"
            )
        )],
    )
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2910Test.php

use crate::php::*;

const BIRD2910: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Bird2910";
const DOG2910: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Dog2910";
const ANIMAL2910: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Animal2910";

/// The classes of the file.
pub fn declare() {
    class(ANIMAL2910)
        .attribute("MappedSuperclass", named! { collection: "animals" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "classification" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "bird" => BIRD2910, "dog" => DOG2910 } },
        )
        .property(
            typed_property("id", "string")
                .private()
                .attribute("Id", named! {}),
        )
        .declare();
    class(BIRD2910)
        .extends(ANIMAL2910)
        .attribute("Document", named! {})
        .declare();
    class(DOG2910)
        .extends(ANIMAL2910)
        .attribute("Document", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2910Test",
    ..TestClass::BASE
};

#[test]
fn testBirdCollectionNameIsAnimals() {
    run(&TEST, "testBirdCollectionNameIsAnimals", |this| {
        assert_equals(
            "animals",
            this.dm()
                .call("getRepository", args![BIRD2910])?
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
                .call("getRepository", args![DOG2910])?
                .call("getClassMetadata", &[])?
                .call("getCollection", &[])?,
        );
        Ok(())
    });
}

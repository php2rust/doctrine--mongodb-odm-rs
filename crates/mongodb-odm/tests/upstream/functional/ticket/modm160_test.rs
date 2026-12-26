//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM160Test.php

use crate::php::*;

const EMBED_MANY_IN_ARRAY_LEVEL0: &str =
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayLevel0";
const EMBED_MANY_IN_ARRAY_LEVEL1: &str =
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayLevel1";
const MODM160_LEVEL2: &str = "Documents\\Functional\\Ticket\\MODM160\\MODM160Level2";
const EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL0: &str =
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayCollectionLevel0";
const EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL1: &str =
    "Documents\\Functional\\Ticket\\MODM160\\EmbedManyInArrayCollectionLevel1";
const EMBED_ONE_LEVEL0: &str = "Documents\\Functional\\Ticket\\MODM160\\EmbedOneLevel0";
const EMBED_ONE_LEVEL1: &str = "Documents\\Functional\\Ticket\\MODM160\\EmbedOneLevel1";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM160Test",
    ..TestClass::BASE
};

#[test]
fn testEmbedManyInArrayMergeNew() {
    run(&TEST, "testEmbedManyInArrayMergeNew", |this| {
        // create a test document
        let mut test = new(EMBED_MANY_IN_ARRAY_LEVEL0, &[])?;
        test.set("name", "embedded test")?;

        let mut level1 = new(EMBED_MANY_IN_ARRAY_LEVEL1, &[])?;
        level1.set("name", "test level1 #1")?;
        test.write(&[property_step("level1"), Step::Push], &level1)?;

        let level2 = new(MODM160_LEVEL2, &[])?;
        level2.set("name", "test level2 #1")?;
        level1.write(&[property_step("level2"), Step::Push], &level2)?;

        this.dm().call("merge", args![test])?;
        Ok(())
    });
}

#[test]
fn testEmbedManyInArrayCollectionMergeNew() {
    run(&TEST, "testEmbedManyInArrayCollectionMergeNew", |this| {
        // create a test document
        let mut test = new(EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL0, &[])?;
        test.set("name", "embedded test")?;

        let mut level1 = new(EMBED_MANY_IN_ARRAY_COLLECTION_LEVEL1, &[])?;
        level1.set("name", "test level1 #1")?;
        test.write(&[property_step("level1"), Step::Push], &level1)?;

        let level2 = new(MODM160_LEVEL2, &[])?;
        level2.set("name", "test level2 #1")?;
        level1.write(&[property_step("level2"), Step::Push], &level2)?;

        this.dm().call("merge", args![test])?;
        Ok(())
    });
}

#[test]
fn testEmbedOneMergeNew() {
    run(&TEST, "testEmbedOneMergeNew", |this| {
        // create a test document
        let test = new(EMBED_ONE_LEVEL0, &[])?;
        test.set("name", "embedded test")?;

        let level1 = new(EMBED_ONE_LEVEL1, &[])?;
        level1.set("name", "test level1 #1")?;
        test.set("level1", &level1)?;

        let level2 = new(MODM160_LEVEL2, &[])?;
        level2.set("name", "test level2 #1")?;
        level1.set("level2", &level2)?;

        this.dm().call("merge", args![test])?;
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Id/IncrementGeneratorTest.php

use crate::php::*;

const INCREMENT_GENERATOR: &str = "Doctrine\\ODM\\MongoDB\\Id\\IncrementGenerator";
const USER: &str = "Documents\\User";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Id\\IncrementGeneratorTest",
    ..TestClass::BASE
};

#[test]
fn testIdGeneratorWithStartingValue() {
    run(&TEST, "testIdGeneratorWithStartingValue", |this| {
        let generator = new(INCREMENT_GENERATOR, &[])?;
        generator.call("setStartingId", args![10])?;

        let collection = this
            .dm()
            .call("getClient", &[])?
            .call("getCollection", args![database(), "doctrine_increment_ids"])?;

        assert_same(
            10,
            generator.call("generate", args![this.dm(), new(USER, &[])?])?,
        );
        let mut result = collection.call("findOne", args![array! { "_id" => "users" }])?;
        assert_same(10, result.at("current_id")?);

        assert_same(
            11,
            generator.call("generate", args![this.dm(), new(USER, &[])?])?,
        );
        result = collection.call("findOne", args![array! { "_id" => "users" }])?;
        assert_same(11, result.at("current_id")?);
        Ok(())
    });
}

#[test]
fn testUsesOneAsStartingValueIfNotOverridden() {
    run(&TEST, "testUsesOneAsStartingValueIfNotOverridden", |this| {
        let generator = new(INCREMENT_GENERATOR, &[])?;

        assert_same(
            1,
            generator.call("generate", args![this.dm(), new(USER, &[])?])?,
        );

        let collection = this
            .dm()
            .call("getClient", &[])?
            .call("getCollection", args![database(), "doctrine_increment_ids"])?;
        let result = collection.call("findOne", args![array! { "_id" => "users" }])?;
        assert_same(1, result.at("current_id")?);
        Ok(())
    });
}

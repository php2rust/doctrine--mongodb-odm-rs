//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/UnionWithTest.php

use crate::php::*;

const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
const USER: &str = "Documents\\User";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\UnionWithTest",
    ..TestClass::BASE
};

#[test]
fn testStageWithClassName() {
    run(&TEST, "testStageWithClassName", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder.call("unionWith", args![USER])?;

        let expected_pipeline =
            array![array! { "$unionWith" => cast_object(array! { "coll" => "users" }) }];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testStageWithCollectionName() {
    run(&TEST, "testStageWithCollectionName", |this| {
        let union_builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        union_builder
            .call("match", &[])?
            .call("field", args!["foo"])?
            .call("equals", args!["bar"])?;

        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder
            .call("unionWith", args!["someRandomCollectionName"])?
            .call("pipeline", args![union_builder])?;

        let expected_pipeline = array![
            array! { "$unionWith" => cast_object(array! { "coll" => "someRandomCollectionName", "pipeline" => array![array! { "$match" => array! { "foo" => "bar" } }] }) }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

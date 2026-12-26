//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/OutTest.php

use crate::php::*;

const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
const USER: &str = "Documents\\User";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const SHARDED_USER: &str = "Documents\\Sharded\\ShardedUser";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\OutTest",
    ..TestClass::BASE
};

#[test]
fn testStageWithClassName() {
    run(&TEST, "testStageWithClassName", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder.call("out", args![USER])?;

        let expected_pipeline = array![array! { "$out" => "users" }];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testStageWithCollectionName() {
    run(&TEST, "testStageWithCollectionName", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder.call("out", args!["someRandomCollectionName"])?;

        let expected_pipeline = array![array! { "$out" => "someRandomCollectionName" }];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testStageWithShardedClassName() {
    run(&TEST, "testStageWithShardedClassName", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(
                "Cannot use class 'Documents\\Sharded\\ShardedUser' as collection for out stage.",
            )
            .thrown_by(|| {
                builder.call("out", args![SHARDED_USER])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testSubsequentOutStagesAreOverwritten() {
    run(&TEST, "testSubsequentOutStagesAreOverwritten", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder
            .call("out", args!["someCollection"])?
            .call("out", args!["otherCollection"])?;

        assert_same(
            array![array! { "$out" => "otherCollection" }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

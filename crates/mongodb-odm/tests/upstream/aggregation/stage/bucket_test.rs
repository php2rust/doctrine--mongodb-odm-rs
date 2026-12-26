//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/BucketTest.php

use crate::php::*;
use crate::upstream::aggregation::{aggregation_operators_provider_trait, aggregation_test_trait};

const BUCKET: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Bucket";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const USER: &str = "Documents\\User";
const CMS_COMMENT: &str = "Documents\\CmsComment";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\BucketTest",
    ..TestClass::BASE
};

#[test]
fn testGroupAccumulators() {
    run_with(
        &TEST,
        "testGroupAccumulators",
        &[aggregation_operators_provider_trait::provideGroupAccumulatorExpressionOperators],
        |this, a| {
            let expected = param(a, 0);
            let operator = param(a, 1);
            let mut args_value = param(a, 2);
            args_value =
                aggregation_operators_provider_trait::resolveArgs(this, args![args_value])?;

            let bucket_stage = new(
                BUCKET,
                args![
                    aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                    this.dm(),
                    new(CLASS_METADATA, args![USER])?
                ],
            )?;
            bucket_stage
                .call("groupBy", args!["$someField"])?
                .call("boundaries", args![1, 2, 3])?
                .call("defaultBucket", args![0])?
                .call("output", &[])?
                .call("field", args!["averageValue"])?
                .call(&text(&operator), &spread(&args_value)?)?;

            assert_same(
                array! { "$bucket" => array! { "groupBy" => "$someField", "boundaries" => array![1, 2, 3], "default" => 0, "output" => array! { "averageValue" => expected } } },
                bucket_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testBuilder() {
    run(&TEST, "testBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("bucket", &[])?
            .call("groupBy", args!["$someField"])?
            .call("boundaries", args![1, 2, 3])?
            .call("defaultBucket", args![0])?
            .call("output", &[])?
            .call("field", args!["averageValue"])?
            .call("avg", args!["$value"])?;

        assert_same(
            array![
                array! { "$bucket" => array! { "groupBy" => "$someField", "boundaries" => array![1, 2, 3], "default" => 0, "output" => array! { "averageValue" => array! { "$avg" => "$value" } } } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testSkipsUndefinedProperties() {
    run(&TEST, "testSkipsUndefinedProperties", |this| {
        let bucket_stage = new(
            BUCKET,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                this.dm(),
                new(CLASS_METADATA, args![USER])?
            ],
        )?;
        bucket_stage
            .call("groupBy", args!["$someField"])?
            .call("boundaries", args![1, 2, 3])?;

        assert_same(
            array! { "$bucket" => array! { "groupBy" => "$someField", "boundaries" => array![1, 2, 3] } },
            bucket_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFieldNameConversion() {
    run(&TEST, "testFieldNameConversion", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![CMS_COMMENT])?;

        builder
            .call("bucket", &[])?
            .call("groupBy", args!["$authorIp"])?
            .call("boundaries", args![1, 2, 3])?
            .call("defaultBucket", args![0])?
            .call("output", &[])?
            .call("field", args!["averageValue"])?
            .call("avg", args!["$value"])?;

        assert_equals(
            array![
                array! { "$bucket" => array! { "groupBy" => "$ip", "boundaries" => array![1, 2, 3], "default" => 0, "output" => array! { "averageValue" => array! { "$avg" => "$value" } } } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

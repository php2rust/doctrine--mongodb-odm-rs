//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/BucketAutoTest.php

use crate::php::*;
use crate::upstream::aggregation::{aggregation_operators_provider_trait, aggregation_test_trait};

const BUCKET_AUTO: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\BucketAuto";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const USER: &str = "Documents\\User";
const CMS_COMMENT: &str = "Documents\\CmsComment";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\BucketAutoTest",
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
                BUCKET_AUTO,
                args![
                    aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                    this.dm(),
                    new(CLASS_METADATA, args![USER])?
                ],
            )?;
            bucket_stage
                .call("groupBy", args!["$someField"])?
                .call("buckets", args![3])?
                .call("granularity", args!["R10"])?
                .call("output", &[])?
                .call("field", args!["averageValue"])?
                .call(&text(&operator), &spread(&args_value)?)?;

            assert_same(
                array! { "$bucketAuto" => array! { "groupBy" => "$someField", "buckets" => 3, "granularity" => "R10", "output" => array! { "averageValue" => expected } } },
                bucket_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("bucketAuto", &[])?
            .call("groupBy", args!["$someField"])?
            .call("buckets", args![3])?
            .call("granularity", args!["R10"])?
            .call("output", &[])?
            .call("field", args!["averageValue"])?
            .call("avg", args!["$value"])?;

        assert_same(
            array![
                array! { "$bucketAuto" => array! { "groupBy" => "$someField", "buckets" => 3, "granularity" => "R10", "output" => array! { "averageValue" => array! { "$avg" => "$value" } } } }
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
            BUCKET_AUTO,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                this.dm(),
                new(CLASS_METADATA, args![USER])?
            ],
        )?;
        bucket_stage
            .call("groupBy", args!["$someField"])?
            .call("buckets", args![3])?;

        assert_same(
            array! { "$bucketAuto" => array! { "groupBy" => "$someField", "buckets" => 3 } },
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
            .call("bucketAuto", &[])?
            .call("groupBy", args!["$authorIp"])?
            .call("buckets", args![3])?
            .call("granularity", args!["R10"])?
            .call("output", &[])?
            .call("field", args!["averageValue"])?
            .call("avg", args!["$value"])?;

        assert_equals(
            array![
                array! { "$bucketAuto" => array! { "groupBy" => "$ip", "buckets" => 3, "granularity" => "R10", "output" => array! { "averageValue" => array! { "$avg" => "$value" } } } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

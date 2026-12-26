//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/CountTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const COUNT: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Count";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\CountTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let count_stage = new(
            COUNT,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                "document_count"
            ],
        )?;

        assert_same(
            array! { "$count" => "document_count" },
            count_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder.call("count", args!["document_count"])?;

        assert_same(
            array![array! { "$count" => "document_count" }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

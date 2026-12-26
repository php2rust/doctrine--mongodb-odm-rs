//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/IndexStatsTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const INDEX_STATS: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\IndexStats";
const STD_CLASS: &str = "stdClass";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\IndexStatsTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let index_stats_stage = new(
            INDEX_STATS,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;

        assert_equals(
            array! { "$indexStats" => new(STD_CLASS, &[])? },
            index_stats_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder.call("indexStats", &[])?;

        assert_equals(
            array![array! { "$indexStats" => new(STD_CLASS, &[])? }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

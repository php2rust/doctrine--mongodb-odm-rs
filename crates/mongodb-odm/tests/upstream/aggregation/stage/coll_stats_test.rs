//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/CollStatsTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const COLL_STATS: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\CollStats";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\CollStatsTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let coll_stats_stage = new(
            COLL_STATS,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;

        assert_same(
            array! { "$collStats" => array![] },
            coll_stats_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testStageWithLatencyStats() {
    run(&TEST, "testStageWithLatencyStats", |this| {
        let coll_stats_stage = new(
            COLL_STATS,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        coll_stats_stage.call("showLatencyStats", &[])?;

        assert_same(
            array! { "$collStats" => array! { "latencyStats" => array! { "histograms" => false } } },
            coll_stats_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testStageWithLatencyStatsHistograms() {
    run(&TEST, "testStageWithLatencyStatsHistograms", |this| {
        let coll_stats_stage = new(
            COLL_STATS,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        coll_stats_stage.call("showLatencyStats", args![true])?;

        assert_same(
            array! { "$collStats" => array! { "latencyStats" => array! { "histograms" => true } } },
            coll_stats_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testStageWithStorageStats() {
    run(&TEST, "testStageWithStorageStats", |this| {
        let coll_stats_stage = new(
            COLL_STATS,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        coll_stats_stage.call("showStorageStats", &[])?;

        assert_same(
            array! { "$collStats" => array! { "storageStats" => array![] } },
            coll_stats_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("collStats", &[])?
            .call("showLatencyStats", args![true])?
            .call("showStorageStats", &[])?;

        assert_same(
            array![
                array! { "$collStats" => array! { "latencyStats" => array! { "histograms" => true }, "storageStats" => array![] } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

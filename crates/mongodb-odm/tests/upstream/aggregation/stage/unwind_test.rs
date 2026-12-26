//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/UnwindTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const UNWIND: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Unwind";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\UnwindTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let unwind_stage = new(
            UNWIND,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                "fieldName"
            ],
        )?;

        assert_same(
            array! { "$unwind" => "fieldName" },
            unwind_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testStageWithNewFields() {
    run(&TEST, "testStageWithNewFields", |this| {
        let unwind_stage = new(
            UNWIND,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                "fieldName"
            ],
        )?;
        unwind_stage
            .call("preserveNullAndEmptyArrays", &[])?
            .call("includeArrayIndex", args!["index"])?;

        assert_same(
            array! { "$unwind" => array! { "path" => "fieldName", "includeArrayIndex" => "index", "preserveNullAndEmptyArrays" => true } },
            unwind_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder.call("unwind", args!["fieldName"])?;

        assert_same(
            array![array! { "$unwind" => "fieldName" }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testSubsequentUnwindStagesArePreserved() {
    run(&TEST, "testSubsequentUnwindStagesArePreserved", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("unwind", args!["fieldName"])?
            .call("unwind", args!["otherField"])?;

        assert_same(
            array![
                array! { "$unwind" => "fieldName" },
                array! { "$unwind" => "otherField" }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

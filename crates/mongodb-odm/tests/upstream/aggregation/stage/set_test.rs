//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/SetTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const SET: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Set";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\SetTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let set_stage = new(
            SET,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        set_stage
            .call("field", args!["product"])?
            .call("multiply", args!["$field", 5])?;

        assert_same(
            array! { "$set" => array! { "product" => array! { "$multiply" => array!["$field", 5] } } },
            set_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("set", &[])?
            .call("field", args!["product"])?
            .call("multiply", args!["$field", 5])?;

        assert_same(
            array![
                array! { "$set" => array! { "product" => array! { "$multiply" => array!["$field", 5] } } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/AddFieldsTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const ADD_FIELDS: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\AddFields";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\AddFieldsTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let add_fields_stage = new(
            ADD_FIELDS,
            args![aggregation_test_trait::getTestAggregationBuilder(
                this,
                &[]
            )?],
        )?;
        add_fields_stage
            .call("field", args!["product"])?
            .call("multiply", args!["$field", 5])?;

        assert_same(
            array! { "$addFields" => array! { "product" => array! { "$multiply" => array!["$field", 5] } } },
            add_fields_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("addFields", &[])?
            .call("field", args!["product"])?
            .call("multiply", args!["$field", 5])?;

        assert_same(
            array![
                array! { "$addFields" => array! { "product" => array! { "$multiply" => array!["$field", 5] } } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

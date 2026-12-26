//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/RedactTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const REDACT: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Redact";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\RedactTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;

        let redact_stage = new(REDACT, args![builder])?;
        redact_stage.call(
            "cond",
            args![
                builder
                    .call("expr", &[])?
                    .call("lte", args!["$accessLevel", 3])?,
                "$$KEEP",
                "$$REDACT"
            ],
        )?;

        assert_same(
            array! { "$redact" => array! { "$cond" => array! { "if" => array! { "$lte" => array!["$accessLevel", 3] }, "then" => "$$KEEP", "else" => "$$REDACT" } } },
            redact_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder.call("redact", &[])?.call(
            "cond",
            args![
                builder
                    .call("expr", &[])?
                    .call("lte", args!["$accessLevel", 3])?,
                "$$KEEP",
                "$$REDACT"
            ],
        )?;

        assert_same(
            array![
                array! { "$redact" => array! { "$cond" => array! { "if" => array! { "$lte" => array!["$accessLevel", 3] }, "then" => "$$KEEP", "else" => "$$REDACT" } } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/UnsetTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const USER: &str = "Documents\\User";
const UNSET_STAGE: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\UnsetStage";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\UnsetTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let document_persister = this
            .dm()
            .call("getUnitOfWork", &[])?
            .call("getDocumentPersister", args![USER])?;
        let unset_stage = new(
            UNSET_STAGE,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                document_persister,
                "id",
                "foo",
                "bar"
            ],
        )?;

        assert_same(
            array! { "$unset" => array!["_id", "foo", "bar"] },
            unset_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder.call("unset", args!["id", "foo", "bar"])?;

        assert_same(
            array![array! { "$unset" => array!["_id", "foo", "bar"] }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

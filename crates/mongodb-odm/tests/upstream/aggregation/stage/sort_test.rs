//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/SortTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const SORT: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Sort";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\SortTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run_with(&TEST, "testStage", &[provideSortOptions], |this, a| {
        let expected_sort = param(a, 0);
        let field = param(a, 1);
        let order = param(a, 2);
        let sort_stage = new(
            SORT,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                field,
                order
            ],
        )?;

        assert_same(
            array! { "$sort" => expected_sort },
            sort_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run_with(
        &TEST,
        "testFromBuilder",
        &[provideSortOptions],
        |this, a| {
            let expected_sort = param(a, 0);
            let field = param(a, 1);
            let order = param(a, 2);
            let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
            builder.call("sort", args![field, order])?;

            assert_same(
                array![array! { "$sort" => expected_sort }],
                builder.call("getPipeline", &[])?,
            );
            Ok(())
        },
    );
}

fn provideSortOptions(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "singleFieldSeparated" => array![array! { "field" => -1 }, "field", "desc"], "singleFieldCombined" => array![array! { "field" => -1 }, array! { "field" => "desc" }], "multipleFields" => array![array! { "field" => -1, "otherField" => 1 }, array! { "field" => "desc", "otherField" => "asc" }], "sortMeta" => array![array! { "field" => array! { "$meta" => "textScore" }, "invalidField" => -1 }, array! { "field" => "textScore", "invalidField" => "nonExistingMetaField" }] },
    )
}

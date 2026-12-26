//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/SortByCountTest.php

use crate::php::*;

const CMS_COMMENT: &str = "Documents\\CmsComment";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\SortByCountTest",
    ..TestClass::BASE
};

#[test]
fn testFieldNameConversion() {
    run(&TEST, "testFieldNameConversion", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![CMS_COMMENT])?;
        builder.call("sortByCount", args!["$authorIp"])?;

        assert_equals(
            array![array! { "$sortByCount" => "$ip" }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

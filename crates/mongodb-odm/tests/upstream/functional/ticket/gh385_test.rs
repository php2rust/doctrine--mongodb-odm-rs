//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH385Test.php

use crate::php::*;

const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const USER: &str = "Documents\\User";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH385Test",
    ..TestClass::BASE
};

#[test]
fn testQueryBuilderShouldPrepareUnmappedFields() {
    run(
        &TEST,
        "testQueryBuilderShouldPrepareUnmappedFields",
        |this| {
            let identifier = new(OBJECT_ID, &[])?;

            let qb = this
                .dm()
                .call("createQueryBuilder", args![USER])?
                .call("upsert", &[])?
                .call("updateOne", &[])?
                .call("field", args!["id"])?
                .call("equals", args![identifier])?
                .call("field", args!["foo.bar.level3a"])?
                .call("inc", args![1])?
                .call("field", args!["foo.bar.level3b"])?
                .call("inc", args![1])?;

            let debug = qb.call("getQuery", &[])?.call("getQuery", &[])?;

            assert_equals(
                array! { "$inc" => array! { "foo.bar.level3a" => 1, "foo.bar.level3b" => 1 } },
                debug.at("newObj")?,
            );

            qb.call("getQuery", &[])?.call("execute", &[])?;

            let check = this
                .dm()
                .call("getDocumentCollection", args![USER])?
                .call("findOne", args![array! { "_id" => identifier }])?;
            assert_not_null(&check);
            assert_true(isset(|| Ok(check.at("foo")?.at("bar")?.at("level3a")?)));
            assert_true(isset(|| Ok(check.at("foo")?.at("bar")?.at("level3b")?)));
            assert_equals(1, check.at("foo")?.at("bar")?.at("level3a")?);
            assert_equals(1, check.at("foo")?.at("bar")?.at("level3b")?);
            Ok(())
        },
    );
}

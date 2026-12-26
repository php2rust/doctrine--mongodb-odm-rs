//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1964Test.php

use crate::php::*;

const GH1964_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1964Document";

/// The classes of the file.
pub fn declare() {
    class(GH1964_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1964Test",
    ..TestClass::BASE
};

#[test]
fn testSortMetaShouldReturnCorrectQuery() {
    run(&TEST, "testSortMetaShouldReturnCorrectQuery", |this| {
        let builder = this
            .dm()
            .call("createQueryBuilder", args![GH1964_DOCUMENT])?;
        builder.call(
            "sort",
            args![array! { "someField1" => 1, "someField2" => -1 }],
        )?;
        builder.call("sortMeta", args!["score", "textScore"])?;
        let query = builder.call("getQuery", &[])?.call("getQuery", &[])?;
        let expects = array! { "someField1" => 1, "someField2" => -1, "score" => array! { "$meta" => "textScore" } };
        assert_equals(&expects, query.at("sort")?);
        Ok(())
    });
}

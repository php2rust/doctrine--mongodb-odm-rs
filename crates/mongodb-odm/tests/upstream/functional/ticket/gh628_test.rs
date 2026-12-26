//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH628Test.php

use crate::php::*;

const GH628_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH628Document";

/// The classes of the file.
pub fn declare() {
    class(GH628_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("foo").attribute("Field", named! { name: "f", r#type: "raw" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH628Test",
    ..TestClass::BASE
};

#[test]
fn testQueryBuilderShouldOnlyPrepareFirstPartOfRawFields() {
    run(
        &TEST,
        "testQueryBuilderShouldOnlyPrepareFirstPartOfRawFields",
        |this| {
            let query = this
                .dm()
                .call("createQueryBuilder", args![GH628_DOCUMENT])?
                .call("field", args!["foo.bar.baz"])?
                .call("equals", args![1])?
                .call("getQuery", &[])?
                .call("getQuery", &[])?;

            let expected = array! { "f.bar.baz" => 1 };

            assert_equals(&expected, query.at("query")?);
            Ok(())
        },
    );
}

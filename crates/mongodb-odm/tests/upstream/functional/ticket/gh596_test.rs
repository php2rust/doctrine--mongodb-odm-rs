//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH596Test.php

use crate::php::{test_case as base, *};

const GH596_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH596Document";

/// The classes of the file.
pub fn declare() {
    class(GH596_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("deleted")
                .default(false)
                .attribute("Field", named! { r#type: "bool" }),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH596Test",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.dm()
        .call("getFilterCollection", &[])?
        .call("enable", args!["testFilter"])?;
    let filter = this
        .dm()
        .call("getFilterCollection", &[])?
        .call("getFilter", args!["testFilter"])?;
    filter.call("setParameter", args!["class", GH596_DOCUMENT])?;
    filter.call("setParameter", args!["field", "deleted"])?;
    filter.call("setParameter", args!["value", false])?;
    Ok(Value::Null)
}

#[test]
fn testExpressionPreparationDoesNotInjectFilterCriteria() {
    run(
        &TEST,
        "testExpressionPreparationDoesNotInjectFilterCriteria",
        |this| {
            let class_value = GH596_DOCUMENT.to_value();

            let repository = this.dm().call("getRepository", args![class_value])?;
            let qb = repository.call("createQueryBuilder", &[])?;
            qb.call(
                "addOr",
                args![
                    qb.call("expr", &[])?
                        .call("field", args!["name"])?
                        .call("equals", args!["foo"])?
                ],
            )?;
            qb.call(
                "addOr",
                args![
                    qb.call("expr", &[])?
                        .call("field", args!["name"])?
                        .call("equals", args!["bar"])?
                ],
            )?;

            let mut query = qb.call("getQuery", &[])?;
            query = query.call("getQuery", &[])?;

            let expected = array! { "$and" => array![array! { "$or" => array![array! { "name" => "foo" }, array! { "name" => "bar" }] }, array! { "deleted" => false }] };

            assert_equals(&expected, query.at("query")?);
            Ok(())
        },
    );
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2251Test.php

use crate::php::*;

const USER: &str = "Documents\\User";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2251Test",
    ..TestClass::BASE
};

#[test]
fn testElemMatchQuery() {
    run_with(
        &TEST,
        "testElemMatchQuery",
        &[|_, _| Ok(array![array!["groups"], array!["groupsSimple"]])],
        |this, a| {
            let field_name = param(a, 0);
            let builder = this.dm().call("createQueryBuilder", args![USER])?;

            let object_ids = array![
                new(OBJECT_ID, args!["5fae9a775ef4492e3c72b3f3"])?,
                new(OBJECT_ID, args!["5fae9a775ef4492e3c72b3f4"])?
            ];

            let not_in = builder
                .call("expr", &[])?
                .call("notIn", args![object_ids])?;
            let elem_match = builder
                .call("expr", &[])?
                .call("field", args![field_name])?
                .call("elemMatch", args![not_in])?;

            builder.call("addNor", args![elem_match])?;

            assert_same(
                array! { "$nor" => array![array! { field_name => array! { "$elemMatch" => array! { "$nin" => object_ids } } }] },
                builder.call("getQueryArray", &[])?,
            );
            Ok(())
        },
    );
}

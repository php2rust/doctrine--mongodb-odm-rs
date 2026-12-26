//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1294Test.php

use crate::php::*;

const GH1294_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1294User";
const REGEX: &str = "MongoDB\\BSON\\Regex";

/// The classes of the file.
pub fn declare() {
    class(GH1294_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "UUID", r#type: "string" }))
        .property(
            property("name")
                .default("")
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1294Test",
    ..TestClass::BASE
};

#[test]
fn testRegexSearchOnIdentifierWithUuidStrategy() {
    run(
        &TEST,
        "testRegexSearchOnIdentifierWithUuidStrategy",
        |this| {
            let user1 = new(GH1294_USER, &[])?;
            user1.set("id", "aaa111aaa")?;
            user1.set("name", "Steven")?;

            let user2 = new(GH1294_USER, &[])?;
            user2.set("id", "bbb111bbb")?;
            user2.set("name", "Jeff")?;

            this.dm().call("persist", args![user1])?;
            this.dm().call("persist", args![user2])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let qb = this.dm().call("createQueryBuilder", args![GH1294_USER])?;

            let res = qb
                .call("field", args!["id"])?
                .call("equals", args![new(REGEX, args!["^bbb.*$", "i"])?])?
                .call("getQueryArray", &[])?;

            assert_instance_of(REGEX, res.at("_id")?);
            assert_equals("^bbb.*$", res.at("_id")?.call("getPattern", &[])?);
            assert_equals("i", res.at("_id")?.call("getFlags", &[])?);
            Ok(())
        },
    );
}

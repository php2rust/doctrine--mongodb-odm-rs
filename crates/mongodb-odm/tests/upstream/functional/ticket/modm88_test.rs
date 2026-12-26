//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM88Test.php

use crate::php::*;

const ARTICLE: &str = "Documents\\Article";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM88Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let article = new(ARTICLE, &[])?;
        article.call("setTitle", args!["Test Title"])?;
        article.call("setBody", args!["Test Body"])?;
        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![ARTICLE])?
            .call("select", args!["_id", "title"])?;
        let q = qb.call("getQuery", &[])?;
        let document = q.call("getSingleResult", &[])?;

        assert_instance_of(ARTICLE, &document);
        assert_equals("Test Title", document.call("getTitle", &[])?);
        assert_null(document.call("getBody", &[])?);

        document.call("setTitle", args!["changed"])?;
        this.dm().call("flush", &[])?;

        let check = this
            .dm()
            .call("getDocumentCollection", args![ARTICLE])?
            .call("findOne", &[])?;
        assert_equals("changed", check.at("title")?);
        assert_equals("Test Body", check.at("body")?);
        Ok(())
    });
}

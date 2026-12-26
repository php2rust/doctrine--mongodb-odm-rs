//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/CustomFieldNameTest.php

use crate::php::*;

const CUSTOM_FIELD_NAME: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomFieldName";

/// The classes of the file.
pub fn declare() {
    class(CUSTOM_FIELD_NAME)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("username").attribute("Field", named! { name: "login", r#type: "string" }),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomFieldNameTest",
    ..TestClass::BASE
};

#[test]
fn testInsertSetsLoginInsteadOfUsername() {
    run(&TEST, "testInsertSetsLoginInsteadOfUsername", |this| {
        let mut test = new(CUSTOM_FIELD_NAME, &[])?;
        test.set("username", "test")?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;

        test = this
            .dm()
            .call("getDocumentCollection", args![CUSTOM_FIELD_NAME])?
            .call("findOne", &[])?;
        assert_array_has_key("login", &test);
        assert_equals("test", test.at("login")?);
        Ok(())
    });
}

#[test]
fn testHydration() {
    run(&TEST, "testHydration", |this| {
        let mut test = new(CUSTOM_FIELD_NAME, &[])?;
        test.set("username", "test")?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("find", args![CUSTOM_FIELD_NAME, test.get("id")?])?;
        assert_not_null(&test);
        assert_equals("test", test.get("username")?);
        Ok(())
    });
}

#[test]
fn testUpdateSetsLoginInsteadOfUsername() {
    run(&TEST, "testUpdateSetsLoginInsteadOfUsername", |this| {
        let mut test = new(CUSTOM_FIELD_NAME, &[])?;
        test.set("username", "test")?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("find", args![CUSTOM_FIELD_NAME, test.get("id")?])?;

        test.set("username", "ok")?;
        this.dm().call("flush", &[])?;

        test = this
            .dm()
            .call("getDocumentCollection", args![CUSTOM_FIELD_NAME])?
            .call("findOne", &[])?;
        assert_array_has_key("login", &test);
        assert_equals("ok", test.at("login")?);
        Ok(())
    });
}

#[test]
fn testFindOneQueryIsPrepared() {
    run(&TEST, "testFindOneQueryIsPrepared", |this| {
        let mut test = new(CUSTOM_FIELD_NAME, &[])?;
        test.set("username", "test")?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("getRepository", args![CUSTOM_FIELD_NAME])?
            .call("findOneBy", args![array! { "username" => "test" }])?;
        assert_not_null(&test);
        assert_equals("test", test.get("username")?);
        Ok(())
    });
}

#[test]
fn testFindQueryIsPrepared() {
    run(&TEST, "testFindQueryIsPrepared", |this| {
        let mut test = new(CUSTOM_FIELD_NAME, &[])?;
        test.set("username", "test")?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("getRepository", args![CUSTOM_FIELD_NAME])?
            .call("findOneBy", args![array! { "username" => "test" }])?;
        assert_not_null(&test);
        assert_equals("test", test.get("username")?);
        Ok(())
    });
}

#[test]
fn testQueryBuilderAndDqlArePrepared() {
    run(&TEST, "testQueryBuilderAndDqlArePrepared", |this| {
        let mut test = new(CUSTOM_FIELD_NAME, &[])?;
        test.set("username", "test")?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![CUSTOM_FIELD_NAME])?
            .call("field", args!["username"])?
            .call("equals", args!["test"])?;
        let query = qb.call("getQuery", &[])?;
        test = query.call("getSingleResult", &[])?;
        assert_instance_of(CUSTOM_FIELD_NAME, &test);
        assert_equals("test", test.get("username")?);
        Ok(())
    });
}

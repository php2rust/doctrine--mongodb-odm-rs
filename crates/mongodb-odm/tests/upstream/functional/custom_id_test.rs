//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/CustomIdTest.php

use crate::php::*;

const ACCOUNT: &str = "Documents\\Account";
const CUSTOM_USER: &str = "Documents\\CustomUser";
const USER: &str = "Documents\\User";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomIdTest",
    ..TestClass::BASE
};

#[test]
fn testSetId() {
    run(&TEST, "testSetId", |this| {
        let account = new(ACCOUNT, &[])?;
        account.call("setName", args!["Jon Test Account"])?;

        let mut user = new(CUSTOM_USER, &[])?;
        user.call("setId", args!["userId"])?;
        user.call("setUsername", args!["jon"])?;
        user.call("setPassword", args!["changeme"])?;
        user.call("setAccount", args![account])?;

        assert_equals("userId", user.call("getId", &[])?);

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        assert_equals("userId", user.call("getId", &[])?);

        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![CUSTOM_USER, user.call("getId", &[])?])?;

        assert_not_null(&user);

        assert_equals("userId", user.call("getId", &[])?);

        this.dm().call("clear", &[])?;
        user = Value::Null;

        user = this.dm().call("find", args![CUSTOM_USER, "userId"])?;

        assert_not_null(&user);

        assert_equals("userId", user.call("getId", &[])?);
        Ok(())
    });
}

#[test]
fn testBatchInsertCustomId() {
    run(&TEST, "testBatchInsertCustomId", |this| {
        // Creating collections before inserting data helps avoid aborted transactions on sharded clusters
        // Without this, the transaction fails because an "error from cluster data placement"
        let sm = this.dm().call("getSchemaManager", &[])?;
        sm.call("createDocumentCollection", args![ACCOUNT])?;
        sm.call("createDocumentCollection", args![CUSTOM_USER])?;
        sm.call("createDocumentCollection", args![USER])?;

        let account = new(ACCOUNT, &[])?;
        account.call("setName", args!["Jon Test Account"])?;

        let mut user1 = new(CUSTOM_USER, &[])?;
        user1.call("setId", args!["userId"])?;
        user1.call("setUsername", args!["user1"])?;
        user1.call("setPassword", args!["changeme"])?;
        user1.call("setAccount", args![account])?;

        let mut user2 = new(USER, &[])?;
        user2.call("setUsername", args!["user2"])?;
        user2.call("setPassword", args!["changeme"])?;
        user2.call("setAccount", args![account])?;

        let mut user3 = new(USER, &[])?;
        user3.call("setUsername", args!["user3"])?;
        user3.call("setPassword", args!["changeme"])?;
        user3.call("setAccount", args![account])?;

        this.dm().call("persist", args![user1])?;
        this.dm().call("persist", args![user2])?;
        this.dm().call("persist", args![user3])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user1 = Value::Null;
        user2 = Value::Null;
        user3 = Value::Null;

        let mut users = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findAll", &[])?;

        assert_count(2, &users);

        let mut results = array! { "userId" => false };
        for (_, user) in users.each()? {
            if identical(user.call("getId", &[])?, "userId") {
                results.write(&[at("userId")], true)?;
            }

            assert_not_null(user.call("getId", &[])?);
            results.write(&[at("ids"), Step::Push], user.call("getId", &[])?)?;
        }

        users = this
            .dm()
            .call("getRepository", args![CUSTOM_USER])?
            .call("findAll", &[])?;

        assert_count(1, &users);

        for (_, user) in users.each()? {
            if identical(user.call("getId", &[])?, "userId") {
                results.write(&[at("userId")], true)?;
            }

            assert_not_null(user.call("getId", &[])?);
            results.write(&[at("ids"), Step::Push], user.call("getId", &[])?)?;
        }

        assert_true(results.at("userId")?);
        assert_count(3, results.at("ids")?);
        Ok(())
    });
}

#[test]
fn testFindUser() {
    run(&TEST, "testFindUser", |this| {
        // Creating collections before inserting data helps avoid aborted transactions on sharded clusters
        // Without this, the transaction fails because an "error from cluster data placement"
        let sm = this.dm().call("getSchemaManager", &[])?;
        sm.call("createDocumentCollection", args![ACCOUNT])?;
        sm.call("createDocumentCollection", args![CUSTOM_USER])?;
        sm.call("createDocumentCollection", args![USER])?;

        let account = new(ACCOUNT, &[])?;
        account.call("setName", args!["Jon Test Account"])?;

        let mut user1 = new(CUSTOM_USER, &[])?;
        user1.call("setId", args!["userId"])?;
        user1.call("setUsername", args!["user1"])?;
        user1.call("setPassword", args!["changeme"])?;
        user1.call("setAccount", args![account])?;

        let mut user2 = new(USER, &[])?;
        user2.call("setUsername", args!["user2"])?;
        user2.call("setPassword", args!["changeme"])?;
        user2.call("setAccount", args![account])?;

        let mut user3 = new(USER, &[])?;
        user3.call("setUsername", args!["user3"])?;
        user3.call("setPassword", args!["changeme"])?;
        user3.call("setAccount", args![account])?;

        this.dm().call("persist", args![user1])?;
        this.dm().call("persist", args![user2])?;
        this.dm().call("persist", args![user3])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user1 = Value::Null;
        user2 = Value::Null;
        user3 = Value::Null;

        let mut user = this.dm().call("find", args![CUSTOM_USER, "userId"])?;

        assert_not_null(&user);
        assert_equals("userId", user.call("getId", &[])?);
        assert_equals("user1", user.call("getUsername", &[])?);

        this.dm().call("clear", &[])?;
        user = Value::Null;

        assert_null(this.dm().call("find", args![USER, "userId"])?);
        assert_null(this.dm().call("find", args![CUSTOM_USER, "asd"])?);
        Ok(())
    });
}

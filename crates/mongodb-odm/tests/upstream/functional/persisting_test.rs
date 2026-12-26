//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/PersistingTest.php

use crate::php::*;

const ACCOUNT: &str = "Documents\\Account";
const USER: &str = "Documents\\User";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\PersistingTest",
    ..TestClass::BASE
};

#[test]
fn testCascadeInsertUpdateAndRemove() {
    run(&TEST, "testCascadeInsertUpdateAndRemove", |this| {
        let account = new(ACCOUNT, &[])?;
        account.call("setName", args!["Jon Test Account"])?;

        let user = new(USER, &[])?;
        user.call("setUsername", args!["jon"])?;
        user.call("setPassword", args!["changeme"])?;
        user.call("setAccount", args![account])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        account.call("setName", args!["w00t"])?;
        this.dm().call("flush", &[])?;

        assert_equals("w00t", user.call("getAccount", &[])?.call("getName", &[])?);

        this.dm().call("remove", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;
        Ok(())
    });
}

#[test]
fn testUpdate() {
    run(&TEST, "testUpdate", |this| {
        let mut user = new(USER, &[])?;
        user.call("setInheritedProperty", args!["cool"])?;
        user.call("setUsername", args!["jon"])?;
        user.call("setPassword", args!["changeme"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;

        assert_not_null(&user);
        user.call("setUsername", args!["w00t"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;
        assert_not_null(&user);
        assert_equals("w00t", user.call("getUsername", &[])?);
        assert_equals("cool", user.call("getInheritedProperty", &[])?);
        Ok(())
    });
}

#[test]
fn testDetach() {
    run(&TEST, "testDetach", |this| {
        let user = new(USER, &[])?;
        user.call("setUsername", args!["jon"])?;
        user.call("setPassword", args!["changeme"])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.call("setUsername", args!["whoop"])?;
        this.dm().call("detach", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let user2 = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;
        assert_not_null(&user2);
        assert_equals("jon", user2.call("getUsername", &[])?);
        Ok(())
    });
}

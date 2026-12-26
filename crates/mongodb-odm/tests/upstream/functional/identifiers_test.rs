//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/IdentifiersTest.php

use crate::php::{test_case as base, *};

const USER: &str = "Documents\\User";
const EVENT: &str = "Documents\\Event";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\IdentifiersTest",
    ..TestClass::BASE
};

#[test]
fn testGetIdentifierValue() {
    run(&TEST, "testGetIdentifierValue", |this| {
        let user = new(USER, &[])?;
        user.call("setUsername", args!["jwage"])?;
        let event = new(EVENT, &[])?;
        event.call("setTitle", args!["test event title"])?;
        event.call("setUser", args![user])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![event])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let mut test = this
            .dm()
            .call("getRepository", args![get_class(args![event])?])?
            .call("find", args![event.call("getId", &[])?])?;

        let user_test = test.call("getUser", &[])?;
        assert_equals(user.call("getId", &[])?, user_test.call("getId", &[])?);
        assert_true(base::isLazyObject(this, args![user_test])?);
        assert_true(this.uow().call("isUninitializedObject", args![user_test])?);

        this.dm().call("clear", &[])?;

        let class_value = this.dm().call(
            "getClassMetadata",
            args![get_class(args![test.call("getUser", &[])?])?],
        )?;

        test = this
            .dm()
            .call("getRepository", args![get_class(args![event])?])?
            .call("find", args![event.call("getId", &[])?])?;

        let found_user = test.call("getUser", &[])?;
        assert_equals(
            user.call("getId", &[])?,
            class_value.call("getIdentifierValue", args![user])?,
        );
        assert_equals(
            user.call("getId", &[])?,
            class_value.call("getFieldValue", args![found_user, "id"])?,
        );
        assert_true(base::isLazyObject(this, args![found_user])?);
        assert_true(
            this.uow()
                .call("isUninitializedObject", args![found_user])?,
        );

        assert_equals("jwage", found_user.call("getUsername", &[])?);
        assert_false(
            this.uow()
                .call("isUninitializedObject", args![found_user])?,
        );
        Ok(())
    });
}

#[test]
fn testIdentifiersAreSet() {
    run(&TEST, "testIdentifiersAreSet", |this| {
        let user = new(USER, &[])?;
        user.call("setUsername", args!["jwage"])?;
        user.call("setPassword", args!["test"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        assert_not_same("", user.call("getId", &[])?);
        Ok(())
    });
}

#[test]
fn testIdentityMap() {
    run(&TEST, "testIdentityMap", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jwage"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.call("getId", &[])?])?;

        user = qb.call("getQuery", &[])?.call("getSingleResult", &[])?;

        assert_same(&user, &user);

        this.dm().call("clear", &[])?;

        let user2 = qb.call("getQuery", &[])?.call("getSingleResult", &[])?;

        assert_not_same(&user, &user2);

        user2.call("setUsername", args!["changed"])?;

        qb.call("refresh", &[])?;

        let user3 = qb.call("getQuery", &[])?.call("getSingleResult", &[])?;

        assert_same(&user2, &user3);
        assert_equals("jwage", user3.call("getUsername", &[])?);

        user3.call("setUsername", args!["changed"])?;

        qb.call("refresh", args![false])?;

        let user4 = qb.call("getQuery", &[])?.call("getSingleResult", &[])?;

        assert_equals("changed", user4.call("getUsername", &[])?);

        qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("findAndUpdate", &[])?
            .call("returnNew", args![true])?
            .call("hydrate", args![true])?
            .call("field", args!["username"])?
            .call("equals", args!["jwage"])?
            .call("field", args!["count"])?
            .call("inc", args![1])?;

        let mut result = qb
            .call("refresh", args![false])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        assert_instance_of(USER, &result);
        assert_equals(0, result.call("getCount", &[])?);

        result = qb
            .call("refresh", args![false])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        assert_instance_of(USER, &result);
        assert_equals(0, result.call("getCount", &[])?);

        result = qb
            .call("refresh", args![true])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        assert_instance_of(USER, &result);
        assert_equals(3, result.call("getCount", &[])?);
        Ok(())
    });
}

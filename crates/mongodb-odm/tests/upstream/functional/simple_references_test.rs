//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/SimpleReferencesTest.php

use crate::php::{test_case as base, *};

const USER: &str = "Documents\\User";
const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const STD_CLASS: &str = "stdClass";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SimpleReferencesTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("user", new(USER, &[])?)?;
    this.get("user")?.call("setUsername", args!["jwage"])?;
    this.set("test", new(SIMPLE_REFERENCE_USER, &[])?)?;
    this.get("test")?.call("setName", args!["test"])?;
    this.get("test")?
        .call("setUser", args![this.get("user")?])?;
    this.get("test")?
        .call("addUser", args![this.get("user")?])?;
    this.get("test")?
        .call("addUser", args![this.get("user")?])?;
    this.dm().call("persist", args![this.get("test")?])?;
    this.dm().call("persist", args![this.get("user")?])?;
    this.dm().call("flush", &[])?;
    this.dm().call("clear", &[])?;
    Ok(Value::Null)
}

#[test]
fn testIndexes() {
    run(&TEST, "testIndexes", |this| {
        let indexes = this
            .dm()
            .call("getSchemaManager", &[])?
            .call("getDocumentIndexes", args![SIMPLE_REFERENCE_USER])?;
        assert_equals(array! { "userId" => 1 }, indexes.at(0)?.at("keys")?);
        Ok(())
    });
}

#[test]
fn testStorage() {
    run(&TEST, "testStorage", |this| {
        let test = this
            .dm()
            .call("getDocumentCollection", args![SIMPLE_REFERENCE_USER])?
            .call("findOne", &[])?;
        assert_not_null(&test);
        assert_instance_of(OBJECT_ID, test.at("userId")?);
        assert_instance_of(OBJECT_ID, test.at("users")?.at(0)?);
        Ok(())
    });
}

#[test]
fn testQuery() {
    run(&TEST, "testQuery", |this| {
        this.set(
            "user",
            this.dm()
                .call("getRepository", args![USER])?
                .call("findOneBy", args![array! { "username" => "jwage" }])?,
        )?;

        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?;
        qb.call("field", args!["user"])?
            .call("references", args![this.get("user")?])?;
        assert_equals(
            array! { "userId" => new(OBJECT_ID, args![this.get("user")?.call("getId", &[])?])? },
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );

        qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?;
        qb.call("field", args!["user"])?
            .call("equals", args![this.get("user")?.call("getId", &[])?])?;
        assert_equals(
            array! { "userId" => new(OBJECT_ID, args![this.get("user")?.call("getId", &[])?])? },
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );

        qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?;
        qb.call("field", args!["user"])?
            .call("in", args![array![this.get("user")?.call("getId", &[])?]])?;
        assert_equals(
            array! { "userId" => array! { "$in" => array![new(OBJECT_ID, args![this.get("user")?.call("getId", &[])?])?] } },
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

#[test]
fn testProxy() {
    run(&TEST, "testProxy", |this| {
        this.set(
            "user",
            this.dm()
                .call("getRepository", args![USER])?
                .call("findOneBy", args![array! { "username" => "jwage" }])?,
        )?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?;
        qb.call("field", args!["user"])?
            .call("references", args![this.get("user")?])?;
        assert_equals(
            array! { "userId" => new(OBJECT_ID, args![this.get("user")?.call("getId", &[])?])? },
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );

        this.dm().call("clear", &[])?;

        let test = qb.call("getQuery", &[])?.call("getSingleResult", &[])?;

        assert_not_null(&test);
        let user = test.call("getUser", &[])?;
        assert_not_null(&user);
        assert_instance_of(USER, &user);
        assert_true(base::isLazyObject(this, args![user])?);
        assert_true(this.uow().call("isUninitializedObject", args![user])?);
        assert_equals("jwage", user.call("getUsername", &[])?);
        assert_false(this.uow().call("isUninitializedObject", args![user])?);
        Ok(())
    });
}

#[test]
fn testPersistentCollectionOwningSide() {
    run(&TEST, "testPersistentCollectionOwningSide", |this| {
        let test = this
            .dm()
            .call("getRepository", args![SIMPLE_REFERENCE_USER])?
            .call("findOneBy", args![array![]])?;
        let users = test.call("getUsers", &[])?.call("toArray", &[])?;
        assert_equals(2, test.call("getUsers", &[])?.call("count", &[])?);
        assert_equals("jwage", current(args![users])?.call("getUsername", &[])?);
        assert_equals("jwage", end(args![users])?.call("getUsername", &[])?);
        Ok(())
    });
}

#[test]
fn testPersistentCollectionInverseSide() {
    run(&TEST, "testPersistentCollectionInverseSide", |this| {
        let user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array![]])?;
        let test = user
            .call("getSimpleReferenceManyInverse", &[])?
            .call("toArray", &[])?;
        assert_equals("test", current(args![test])?.call("getName", &[])?);
        Ok(())
    });
}

#[test]
fn testOneInverseSide() {
    run(&TEST, "testOneInverseSide", |this| {
        let user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array![]])?;
        let test = user.call("getSimpleReferenceOneInverse", &[])?;
        assert_equals("test", test.call("getName", &[])?);
        Ok(())
    });
}

#[test]
fn testQueryForNonIds() {
    run(&TEST, "testQueryForNonIds", |this| {
        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?;
        qb.call("field", args!["user"])?
            .call("equals", args![Value::Null])?;
        assert_equals(
            array! { "userId" => Value::Null },
            qb.call("getQueryArray", &[])?,
        );

        qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?;
        qb.call("field", args!["user"])?
            .call("notEqual", args![Value::Null])?;
        assert_equals(
            array! { "userId" => array! { "$ne" => Value::Null } },
            qb.call("getQueryArray", &[])?,
        );

        qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?;
        qb.call("field", args!["user"])?
            .call("exists", args![true])?;
        assert_equals(
            array! { "userId" => array! { "$exists" => true } },
            qb.call("getQueryArray", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testRemoveDocumentByEmptyRefMany() {
    run(&TEST, "testRemoveDocumentByEmptyRefMany", |this| {
        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?;
        qb.call("field", args!["users"])?
            .call("equals", args![array![]])?;
        assert_equals(
            array! { "users" => array![] },
            qb.call("getQueryArray", &[])?,
        );

        qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?;
        qb.call("field", args!["users"])?
            .call("equals", args![new(STD_CLASS, &[])?])?;
        assert_equals(
            array! { "users" => new(STD_CLASS, &[])? },
            qb.call("getQueryArray", &[])?,
        );
        Ok(())
    });
}

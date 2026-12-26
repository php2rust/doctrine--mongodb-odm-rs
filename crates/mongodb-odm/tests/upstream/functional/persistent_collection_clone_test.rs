//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/PersistentCollectionCloneTest.php

use crate::php::{test_case as base, *};

const CMS_USER: &str = "Documents\\CmsUser";
const CMS_GROUP: &str = "Documents\\CmsGroup";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\PersistentCollectionCloneTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    let user1 = new(CMS_USER, &[])?;
    user1.set("username", "beberlei")?;
    user1.set("name", "Benjamin")?;
    user1.set("status", "active")?;
    let group1 = new(CMS_GROUP, &[])?;
    group1.set("name", "test")?;
    let group2 = new(CMS_GROUP, &[])?;
    group2.set("name", "test")?;
    user1.call("addGroup", args![group1])?;
    user1.call("addGroup", args![group2])?;
    let user2 = new(CMS_USER, &[])?;
    user2.set("username", "romanb")?;
    user2.set("name", "Roman")?;
    user2.set("status", "active")?;

    this.dm().call("persist", args![user1])?;
    this.dm().call("persist", args![user2])?;
    this.dm().call("persist", args![group1])?;
    this.dm().call("persist", args![group2])?;
    this.dm().call("flush", &[])?;
    this.dm().call("clear", &[])?;

    this.set(
        "user1",
        this.dm()
            .call("find", args![get_class(args![user1])?, user1.get("id")?])?,
    )?;
    this.set(
        "user2",
        this.dm()
            .call("find", args![get_class(args![user1])?, user2.get("id")?])?,
    )?;
    Ok(Value::Null)
}

#[test]
fn testClonePersistentCollectionAndReuse() {
    run(&TEST, "testClonePersistentCollectionAndReuse", |this| {
        let mut user1 = this.get("user1")?;

        user1.set("groups", clone_object(&user1.get("groups")?)?)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user1 = this
            .dm()
            .call("find", args![get_class(args![user1])?, user1.get("id")?])?;

        assert_count(2, user1.get("groups")?);
        Ok(())
    });
}

#[test]
fn testClonePersistentCollectionAndShare() {
    run(&TEST, "testClonePersistentCollectionAndShare", |this| {
        let mut user1 = this.get("user1")?;
        let mut user2 = this.get("user2")?;

        user2.set("groups", clone_object(&user1.get("groups")?)?)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user1 = this
            .dm()
            .call("find", args![get_class(args![user1])?, user1.get("id")?])?;
        user2 = this
            .dm()
            .call("find", args![get_class(args![user1])?, user2.get("id")?])?;

        assert_count(2, user1.get("groups")?);
        assert_count(2, user2.get("groups")?);
        Ok(())
    });
}

#[test]
fn testCloneThenDirtyPersistentCollection() {
    run(&TEST, "testCloneThenDirtyPersistentCollection", |this| {
        let mut user1 = this.get("user1")?;
        let mut user2 = this.get("user2")?;

        let group3 = new(CMS_GROUP, &[])?;
        group3.set("name", "test")?;
        user2.set("groups", clone_object(&user1.get("groups")?)?)?;
        user2.get("groups")?.call("add", args![group3])?;

        this.dm().call("persist", args![group3])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user1 = this
            .dm()
            .call("find", args![get_class(args![user1])?, user1.get("id")?])?;
        user2 = this
            .dm()
            .call("find", args![get_class(args![user1])?, user2.get("id")?])?;

        assert_count(3, user2.get("groups")?);
        assert_count(2, user1.get("groups")?);
        Ok(())
    });
}

#[test]
fn testNotCloneAndPassAroundFlush() {
    run(&TEST, "testNotCloneAndPassAroundFlush", |this| {
        let mut user1 = this.get("user1")?;
        let mut user2 = this.get("user2")?;

        let group3 = new(CMS_GROUP, &[])?;
        group3.set("name", "test")?;
        user2.set("groups", user1.get("groups")?)?;
        user2.get("groups")?.call("add", args![group3])?;

        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, user1.get("groups")?);
        assert_count(1, user1.get("groups")?.call("getInsertDiff", &[])?);

        this.dm().call("persist", args![group3])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user1 = this
            .dm()
            .call("find", args![get_class(args![user1])?, user1.get("id")?])?;
        user2 = this
            .dm()
            .call("find", args![get_class(args![user1])?, user2.get("id")?])?;

        assert_count(3, user2.get("groups")?);
        assert_count(3, user1.get("groups")?);
        Ok(())
    });
}

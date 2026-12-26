//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH909Test.php

use crate::php::*;

const USER: &str = "Documents\\User";
const GROUP: &str = "Documents\\Group";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const PHONENUMBER: &str = "Documents\\Phonenumber";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH909Test",
    ..TestClass::BASE
};

#[test]
fn testManyReferenceAddAndPersist() {
    run(&TEST, "testManyReferenceAddAndPersist", |this| {
        let mut user = new(USER, &[])?;
        user.call("addGroup", args![new(GROUP, args!["Group A"])?])?;
        user.call("addGroup", args![new(GROUP, args!["Group B"])?])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;

        let groups = user.call("getGroups", &[])?;
        assert_count(2, &groups);
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &groups);
        assert_true(groups.call("isInitialized", &[])?);

        user.call("addGroup", args![new(GROUP, args!["Group C"])?])?;
        assert_count(3, &groups);
        assert_true(groups.call("isInitialized", &[])?);

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        groups.call("initialize", &[])?;
        assert_count(3, &groups);
        assert_true(groups.call("isInitialized", &[])?);

        user.call("addGroup", args![new(GROUP, args!["Group D"])?])?;
        assert_count(4, &groups);
        assert_true(groups.call("isInitialized", &[])?);

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        assert_count(4, &groups);
        assert_true(groups.call("isInitialized", &[])?);
        Ok(())
    });
}

#[test]
fn testManyEmbeddedAddAndPersist() {
    run(&TEST, "testManyEmbeddedAddAndPersist", |this| {
        let mut user = new(USER, &[])?;
        user.call(
            "addPhoneNumber",
            args![new(PHONENUMBER, args!["111-111-1111"])?],
        )?;
        user.call(
            "addPhoneNumber",
            args![new(PHONENUMBER, args!["222-222-2222"])?],
        )?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;

        let phone_numbers = user.call("getPhoneNumbers", &[])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &phone_numbers);
        assert_count(2, &phone_numbers);
        assert_true(phone_numbers.call("isInitialized", &[])?);

        user.call(
            "addPhoneNumber",
            args![new(PHONENUMBER, args!["333-333-3333"])?],
        )?;
        assert_count(3, &phone_numbers);
        assert_true(phone_numbers.call("isInitialized", &[])?);

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        phone_numbers.call("initialize", &[])?;
        assert_count(3, &phone_numbers);
        assert_true(phone_numbers.call("isInitialized", &[])?);
        Ok(())
    });
}

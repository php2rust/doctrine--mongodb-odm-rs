//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/CommitImprovementTest.php

use crate::php::{test_case as base, *};

const COMMAND_LOGGER: &str = "Doctrine\\ODM\\MongoDB\\APM\\CommandLogger";
const USER: &str = "Documents\\User";
const PHONEBOOK: &str = "Documents\\Phonebook";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const VERSIONED_USER: &str = "Documents\\VersionedUser";
const LOCK_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\LockException";
const PHONENUMBER_MACHINE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\PhonenumberMachine";
const EVENT_SUBSCRIBER: &str = "Doctrine\\Common\\EventSubscriber";
const EVENTS_POSTPERSIST: &str = "postPersist";
const EVENTS_POSTUPDATE: &str = "postUpdate";

/// The classes of the file.
pub fn declare() {
    class(PHONENUMBER_MACHINE)
        .implements(EVENT_SUBSCRIBER)
        .property(
            typed_property("numbers", "array")
                .private()
                .default(array!["12345678", "87654321"]),
        )
        .property(typed_property("numberId", "int").private().default(0))
        .method("getSubscribedEvents", |_, _| {
            Ok(array![EVENTS_POSTPERSIST, EVENTS_POSTUPDATE])
        })
        .method("__call", |this, a| {
            let event_name = param(a, 0);
            let args_value = param(a, 1);
            let document = args_value.at(0)?.call("getDocument", &[])?;
            if !document.is(USER) {
                return Ok(Value::Null);
            }

            // hey I just met you, and this is crazy!
            document.call(
                "addPhonenumber",
                args![new(
                    PHONENUMBER,
                    args![this.get("numbers")?.at({
                        let old = this.get("numberId")?;
                        this.set(
                            "numberId",
                            ops::add(&this.get("numberId")?, &Value::Int(1))?,
                        )?;
                        old
                    })?]
                )?],
            )?;

            // and call me maybe ;)
            // recomputing change set in postPersist will schedule document for update
            // which would be handled in same commit(), we're not checking for this
            if !identical(&event_name, EVENTS_POSTUPDATE) {
                return Ok(Value::Null);
            }

            // prove that even this won't break our flow
            let dm = args_value.at(0)?.call("getDocumentManager", &[])?;
            dm.call("getUnitOfWork", &[])?.call(
                "recomputeSingleDocumentChangeSet",
                args![
                    dm.call("getClassMetadata", args![get_class(args![document])?])?,
                    document
                ],
            )?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CommitImprovementTest",
    set_up: setUp,
    tear_down: tearDown,
    allows_transactions: false,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("logger", new(COMMAND_LOGGER, &[])?)?;
    this.get("logger")?.call("register", &[])?;
    Ok(Value::Null)
}

fn tearDown(this: &Case, _: &[Value]) -> R {
    this.get("logger")?.call("unregister", &[])?;

    base::tearDown(this, &[])?;
    Ok(Value::Null)
}

#[test]
fn testInsertIncludesAllNestedCollections() {
    run(&TEST, "testInsertIncludesAllNestedCollections", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["malarzm"])?;
        let private_book = new(PHONEBOOK, args!["Private"])?;
        private_book.call(
            "addPhonenumber",
            args![new(PHONENUMBER, args!["12345678"])?],
        )?;
        user.call("addPhonebook", args![private_book])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        assert_count(1, this.get("logger")?);
        this.dm().call("clear", &[])?;

        user = this.dm().call(
            "find",
            args![get_class(args![user])?, user.call("getId", &[])?],
        )?;
        assert_equals("malarzm", user.call("getUsername", &[])?);
        assert_count(1, user.call("getPhonebooks", &[])?);
        assert_equals(
            "Private",
            user.call("getPhonebooks", &[])?
                .call("first", &[])?
                .call("getTitle", &[])?,
        );
        assert_count(
            1,
            user.call("getPhonebooks", &[])?
                .call("first", &[])?
                .call("getPhonenumbers", &[])?,
        );
        assert_equals(
            "12345678",
            user.call("getPhonebooks", &[])?
                .call("first", &[])?
                .call("getPhonenumbers", &[])?
                .call("first", &[])?
                .call("getPhonenumber", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testCollectionsAreUpdatedJustAfterOwningDocument() {
    run(
        &TEST,
        "testCollectionsAreUpdatedJustAfterOwningDocument",
        |this| {
            let mut user = new(VERSIONED_USER, &[])?;
            user.call("setUsername", args!["malarzm"])?;
            let private_book = new(PHONEBOOK, args!["Private"])?;
            private_book.call(
                "addPhonenumber",
                args![new(PHONENUMBER, args!["12345678"])?],
            )?;
            user.call("addPhonebook", args![private_book])?;
            let troll = new(VERSIONED_USER, &[])?;
            troll.call("setUsername", args!["Troll"])?;
            this.dm().call("persist", args![user])?;
            this.dm().call("persist", args![troll])?;
            this.dm().call("flush", &[])?;

            private_book.call(
                "addPhonenumber",
                args![new(PHONENUMBER, args!["87654321"])?],
            )?;
            troll.call("setUsername", args!["Trollsky"])?;
            troll.call("setVersion", args![3])?;
            let result = (|| -> R<()> {
                this.dm().call("flush", &[])?;
                Ok(())
            })();
            match result {
                Ok(()) => {}
                Err(thrown) if thrown_is(&thrown, LOCK_EXCEPTION) => {}
                Err(thrown) => return Err(thrown),
            }

            this.dm().call("clear", &[])?;
            user = this.dm().call(
                "find",
                args![get_class(args![user])?, user.call("getId", &[])?],
            )?;
            let phonenumbers = user
                .call("getPhonebooks", &[])?
                .call("first", &[])?
                .call("getPhonenumbers", &[])?;
            assert_count(2, &phonenumbers);
            assert_equals("12345678", phonenumbers.at(0)?.call("getPhonenumber", &[])?);
            assert_equals("87654321", phonenumbers.at(1)?.call("getPhonenumber", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testSchedulingCollectionDeletionAfterSchedulingForUpdate() {
    run(
        &TEST,
        "testSchedulingCollectionDeletionAfterSchedulingForUpdate",
        |this| {
            let mut user = new(USER, &[])?;
            user.call(
                "addPhonenumber",
                args![new(PHONENUMBER, args!["12345678"])?],
            )?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;

            user.call(
                "addPhonenumber",
                args![new(PHONENUMBER, args!["87654321"])?],
            )?;
            this.uow().call(
                "computeChangeSet",
                args![
                    this.dm()
                        .call("getClassMetadata", args![get_class(args![user])?])?,
                    user
                ],
            )?;
            assert_true(this.uow().call(
                "isCollectionScheduledForUpdate",
                args![user.call("getPhonenumbers", &[])?],
            )?);
            assert_false(this.uow().call(
                "isCollectionScheduledForDeletion",
                args![user.call("getPhonenumbers", &[])?],
            )?);

            user.call("getPhonenumbers", &[])?.call("clear", &[])?;
            this.uow().call(
                "computeChangeSet",
                args![
                    this.dm()
                        .call("getClassMetadata", args![get_class(args![user])?])?,
                    user
                ],
            )?;
            assert_false(this.uow().call(
                "isCollectionScheduledForUpdate",
                args![user.call("getPhonenumbers", &[])?],
            )?);
            assert_true(this.uow().call(
                "isCollectionScheduledForDeletion",
                args![user.call("getPhonenumbers", &[])?],
            )?);
            this.get("logger")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this.dm().call(
                "find",
                args![get_class(args![user])?, user.call("getId", &[])?],
            )?;
            assert_empty(user.call("getPhonenumbers", &[])?);
            Ok(())
        },
    );
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1132Test.php

use crate::php::*;

const USER: &str = "Documents\\User";
const PHONENUMBER: &str = "Documents\\Phonenumber";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1132Test",
    ..TestClass::BASE
};

#[test]
fn testClonedPersistentCollectionCanBeClearedAndUsedInNewDocument() {
    run(
        &TEST,
        "testClonedPersistentCollectionCanBeClearedAndUsedInNewDocument",
        |this| {
            let mut u = new(USER, &[])?;
            u.call("getPhonenumbers", &[])?
                .call("add", args![new(PHONENUMBER, args!["123456"])?])?;
            this.dm().call("persist", args![u])?;
            this.dm().call("flush", &[])?;

            let mut u2 = new(USER, &[])?;
            u2.call(
                "setPhonenumbers",
                args![clone_object(&u.call("getPhonenumbers", &[])?)?],
            )?;
            u2.call("getPhonenumbers", &[])?.call("clear", &[])?;
            this.dm().call("persist", args![u2])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            u = this
                .dm()
                .call("find", args![get_class(args![u])?, u.call("getId", &[])?])?;
            assert_count(1, u.call("getPhonenumbers", &[])?);

            u2 = this
                .dm()
                .call("find", args![get_class(args![u2])?, u2.call("getId", &[])?])?;
            assert_empty(u2.call("getPhonenumbers", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testClonedPersistentCollectionCanBeClearedAndUsedInManagedDocument() {
    run(
        &TEST,
        "testClonedPersistentCollectionCanBeClearedAndUsedInManagedDocument",
        |this| {
            let mut u = new(USER, &[])?;
            u.call("getPhonenumbers", &[])?
                .call("add", args![new(PHONENUMBER, args!["123456"])?])?;
            let mut u2 = new(USER, &[])?;
            this.dm().call("persist", args![u])?;
            this.dm().call("persist", args![u2])?;
            this.dm().call("flush", &[])?;

            u2.call(
                "setPhonenumbers",
                args![clone_object(&u.call("getPhonenumbers", &[])?)?],
            )?;
            u2.call("getPhonenumbers", &[])?.call("clear", &[])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            u = this
                .dm()
                .call("find", args![get_class(args![u])?, u.call("getId", &[])?])?;
            assert_count(1, u.call("getPhonenumbers", &[])?);

            u2 = this
                .dm()
                .call("find", args![get_class(args![u2])?, u2.call("getId", &[])?])?;
            assert_empty(u2.call("getPhonenumbers", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testClonedPersistentCollectionUpdatesCorrectly() {
    run(
        &TEST,
        "testClonedPersistentCollectionUpdatesCorrectly",
        |this| {
            let mut u = new(USER, &[])?;
            u.call("getPhonenumbers", &[])?
                .call("add", args![new(PHONENUMBER, args!["123456"])?])?;
            let mut u2 = new(USER, &[])?;
            u2.call("getPhonenumbers", &[])?
                .call("add", args![new(PHONENUMBER, args!["9876543"])?])?;
            u2.call("getPhonenumbers", &[])?
                .call("add", args![new(PHONENUMBER, args!["7654321"])?])?;
            this.dm().call("persist", args![u])?;
            this.dm().call("persist", args![u2])?;
            this.dm().call("flush", &[])?;

            u2.call(
                "setPhonenumbers",
                args![clone_object(&u.call("getPhonenumbers", &[])?)?],
            )?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            u = this
                .dm()
                .call("find", args![get_class(args![u])?, u.call("getId", &[])?])?;
            assert_count(1, u.call("getPhonenumbers", &[])?);

            u2 = this
                .dm()
                .call("find", args![get_class(args![u2])?, u2.call("getId", &[])?])?;
            assert_count(1, u2.call("getPhonenumbers", &[])?);
            assert_same(
                "123456",
                u2.call("getPhonenumbers", &[])?
                    .call("first", &[])?
                    .call("getPhonenumber", &[])?,
            );
            Ok(())
        },
    );
}

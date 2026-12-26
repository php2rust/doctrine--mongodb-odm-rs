//! Upstream: doctrine/mongodb-odm tests/Tests/UnitOfWorkTransactionalCommitConsistencyTest.php

use crate::php::{test_case as base, *};

const FORUM_USER: &str = "Documents\\ForumUser";
const FRIEND_USER: &str = "Documents\\FriendUser";
const THROWABLE: &str = "Throwable";
const BULK_WRITE_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\BulkWriteException";
const USER: &str = "Documents\\User";
const ADDRESS: &str = "Documents\\Address";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const CLIENT: &str = "MongoDB\\Client";
const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\UnitOfWorkTransactionalCommitConsistencyTest",
    set_up: setUp,
    document_manager: createTestDocumentManager,
    configuration: getConfiguration,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    base::skipTestIfNoTransactionSupport(this, &[])?;
    Ok(Value::Null)
}

#[test]
fn testFatalInsertError() {
    run(&TEST, "testFatalInsertError", |this| {
        let first_user = new(FORUM_USER, &[])?;
        first_user.set("username", "alcaeus")?;
        this.uow().call("persist", args![first_user])?;

        let second_user = new(FORUM_USER, &[])?;
        second_user.set("username", "jmikola")?;
        this.uow().call("persist", args![second_user])?;

        let friend_user = new(FRIEND_USER, args!["GromNaN"])?;
        this.uow().call("persist", args![friend_user])?;

        base::createFailPoint(this, args!["insert"])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                let e = exception(&thrown);
                assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                assert_same(192, e.call("getCode", &[])?);
            }
            Err(thrown) => return Err(thrown),
        }

        assert_same(
            0,
            this.dm()
                .call("getDocumentCollection", args![FORUM_USER])?
                .call("countDocuments", &[])?,
        );

        assert_same(
            0,
            this.dm()
                .call("getDocumentCollection", args![FRIEND_USER])?
                .call("countDocuments", &[])?,
        );

        assert_true(this.uow().call("isScheduledForInsert", args![first_user])?);
        assert_not_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![first_user])?,
        );

        assert_true(
            this.uow()
                .call("isScheduledForInsert", args![second_user])?,
        );
        assert_not_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![second_user])?,
        );

        assert_true(
            this.uow()
                .call("isScheduledForInsert", args![friend_user])?,
        );
        assert_not_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![friend_user])?,
        );
        Ok(())
    });
}

#[test]
fn testTransientInsertError() {
    run(&TEST, "testTransientInsertError", |this| {
        let first_user = new(FORUM_USER, &[])?;
        first_user.set("username", "alcaeus")?;
        this.uow().call("persist", args![first_user])?;

        let second_user = new(FORUM_USER, &[])?;
        second_user.set("username", "jmikola")?;
        this.uow().call("persist", args![second_user])?;

        let friend_user = new(FRIEND_USER, args!["GromNaN"])?;
        this.uow().call("persist", args![friend_user])?;

        // Add a failpoint that triggers a transient error. The transaction will be retried and succeeds
        base::createFailPoint(this, args!["insert", true])?;

        this.uow().call("commit", &[])?;

        assert_same(
            2,
            this.dm()
                .call("getDocumentCollection", args![FORUM_USER])?
                .call("countDocuments", &[])?,
        );

        assert_same(
            1,
            this.dm()
                .call("getDocumentCollection", args![FRIEND_USER])?
                .call("countDocuments", &[])?,
        );

        assert_false(this.uow().call("isScheduledForInsert", args![first_user])?);
        assert_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![first_user])?,
        );

        assert_false(
            this.uow()
                .call("isScheduledForInsert", args![second_user])?,
        );
        assert_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![second_user])?,
        );

        assert_false(
            this.uow()
                .call("isScheduledForInsert", args![friend_user])?,
        );
        assert_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![friend_user])?,
        );
        Ok(())
    });
}

#[test]
fn testMultipleTransientErrors() {
    run(&TEST, "testMultipleTransientErrors", |this| {
        let first_user = new(FORUM_USER, &[])?;
        first_user.set("username", "alcaeus")?;
        this.uow().call("persist", args![first_user])?;

        let second_user = new(FORUM_USER, &[])?;
        second_user.set("username", "jmikola")?;
        this.uow().call("persist", args![second_user])?;

        let friend_user = new(FRIEND_USER, args!["GromNaN"])?;
        this.uow().call("persist", args![friend_user])?;

        // Add a failpoint that triggers multiple transient errors. The transaction is expected to fail
        base::createFailPoint(this, args!["insert", true, 2])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                let e = exception(&thrown);
                assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                assert_same(192, e.call("getCode", &[])?);
            }
            Err(thrown) => return Err(thrown),
        }

        assert_same(
            0,
            this.dm()
                .call("getDocumentCollection", args![FORUM_USER])?
                .call("countDocuments", &[])?,
        );

        assert_same(
            0,
            this.dm()
                .call("getDocumentCollection", args![FRIEND_USER])?
                .call("countDocuments", &[])?,
        );

        assert_true(this.uow().call("isScheduledForInsert", args![first_user])?);
        assert_not_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![first_user])?,
        );

        assert_true(
            this.uow()
                .call("isScheduledForInsert", args![second_user])?,
        );
        assert_not_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![second_user])?,
        );

        assert_true(
            this.uow()
                .call("isScheduledForInsert", args![friend_user])?,
        );
        assert_not_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![friend_user])?,
        );
        Ok(())
    });
}

#[test]
fn testDuplicateKeyError() {
    run(&TEST, "testDuplicateKeyError", |this| {
        // Create a unique index on the collection to let the second insert fail
        let collection = this.dm().call("getDocumentCollection", args![FORUM_USER])?;
        collection.call(
            "createIndex",
            args![array! { "username" => 1 }, array! { "unique" => true }],
        )?;

        let first_user = new(FORUM_USER, &[])?;
        first_user.set("username", "alcaeus")?;
        this.uow().call("persist", args![first_user])?;

        let second_user = new(FORUM_USER, &[])?;
        second_user.set("username", "alcaeus")?;
        this.uow().call("persist", args![second_user])?;

        let third_user = new(FORUM_USER, &[])?;
        third_user.set("username", "jmikola")?;
        this.uow().call("persist", args![third_user])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                let e = exception(&thrown);
                assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                assert_same(11_000, e.call("getCode", &[])?);

                // Duplicate key
            }
            Err(thrown) => return Err(thrown),
        }

        // No users inserted
        assert_same(
            0,
            this.dm()
                .call("getDocumentCollection", args![FORUM_USER])?
                .call("countDocuments", &[])?,
        );

        assert_true(this.uow().call("isScheduledForInsert", args![first_user])?);
        assert_not_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![first_user])?,
        );

        assert_true(
            this.uow()
                .call("isScheduledForInsert", args![second_user])?,
        );
        assert_not_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![second_user])?,
        );

        assert_true(this.uow().call("isScheduledForInsert", args![third_user])?);
        assert_not_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![third_user])?,
        );
        Ok(())
    });
}

#[test]
fn testFatalInsertErrorWithEmbeddedDocument() {
    run(&TEST, "testFatalInsertErrorWithEmbeddedDocument", |this| {
        // Create a unique index on the collection to let the second insert fail
        let collection = this.dm().call("getDocumentCollection", args![USER])?;
        collection.call(
            "createIndex",
            args![array! { "username" => 1 }, array! { "unique" => true }],
        )?;

        let first_address = new(ADDRESS, &[])?;
        first_address.call("setCity", args!["Olching"])?;
        let first_user = new(USER, &[])?;
        first_user.call("setUsername", args!["alcaeus"])?;
        first_user.call("setAddress", args![first_address])?;

        let second_address = new(ADDRESS, &[])?;
        second_address.call("setCity", args!["Olching"])?;
        let second_user = new(USER, &[])?;
        second_user.call("setUsername", args!["alcaeus"])?;
        second_user.call("setAddress", args![second_address])?;

        this.uow().call("persist", args![first_user])?;
        this.uow().call("persist", args![second_user])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                let e = exception(&thrown);
                assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                assert_same(11_000, e.call("getCode", &[])?);
            }
            Err(thrown) => return Err(thrown),
        }

        assert_same(0, collection.call("countDocuments", &[])?);

        assert_true(this.uow().call("isScheduledForInsert", args![first_user])?);
        assert_not_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![first_user])?,
        );
        assert_true(
            this.uow()
                .call("isScheduledForInsert", args![first_address])?,
        );
        assert_not_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![first_address])?,
        );

        assert_true(
            this.uow()
                .call("isScheduledForInsert", args![second_user])?,
        );
        assert_not_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![second_user])?,
        );
        assert_true(
            this.uow()
                .call("isScheduledForInsert", args![second_address])?,
        );
        assert_not_equals(
            array![],
            this.uow()
                .call("getDocumentChangeSet", args![second_address])?,
        );
        Ok(())
    });
}

#[test]
fn testFatalUpsertError() {
    run(&TEST, "testFatalUpsertError", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("id", new(OBJECT_ID, &[])?)?;

        // Specifying an identifier makes this an upsert
        user.set("username", "alcaeus")?;
        this.uow().call("persist", args![user])?;

        base::createFailPoint(this, args!["update"])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                let e = exception(&thrown);
                assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                assert_same(192, e.call("getCode", &[])?);
            }
            Err(thrown) => return Err(thrown),
        }

        // No document was inserted
        assert_same(
            0,
            this.dm()
                .call("getDocumentCollection", args![FORUM_USER])?
                .call("countDocuments", &[])?,
        );

        assert_true(this.uow().call("isScheduledForUpsert", args![user])?);
        assert_not_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![user])?,
        );
        Ok(())
    });
}

#[test]
fn testTransientUpsertError() {
    run(&TEST, "testTransientUpsertError", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("id", new(OBJECT_ID, &[])?)?;

        // Specifying an identifier makes this an upsert
        user.set("username", "alcaeus")?;
        this.uow().call("persist", args![user])?;

        base::createFailPoint(this, args!["update", true])?;

        this.uow().call("commit", &[])?;

        assert_same(
            1,
            this.dm()
                .call("getDocumentCollection", args![FORUM_USER])?
                .call("countDocuments", &[])?,
        );

        assert_false(this.uow().call("isScheduledForUpsert", args![user])?);
        assert_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![user])?,
        );
        Ok(())
    });
}

#[test]
fn testFatalUpdateError() {
    run(&TEST, "testFatalUpdateError", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("username", "alcaeus")?;
        this.uow().call("persist", args![user])?;
        this.uow().call("commit", &[])?;

        user.set("username", "jmikola")?;

        base::createFailPoint(this, args!["update"])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                let e = exception(&thrown);
                assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                assert_same(192, e.call("getCode", &[])?);
            }
            Err(thrown) => return Err(thrown),
        }

        assert_same(
            1,
            this.dm()
                .call("getDocumentCollection", args![FORUM_USER])?
                .call("countDocuments", args![array! { "username" => "alcaeus" }])?,
        );

        assert_true(this.uow().call("isScheduledForUpdate", args![user])?);
        assert_not_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![user])?,
        );
        Ok(())
    });
}

#[test]
fn testTransientUpdateError() {
    run(&TEST, "testTransientUpdateError", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("username", "alcaeus")?;
        this.uow().call("persist", args![user])?;
        this.uow().call("commit", &[])?;

        user.set("username", "jmikola")?;

        base::createFailPoint(this, args!["update", true])?;

        this.uow().call("commit", &[])?;

        assert_same(
            1,
            this.dm()
                .call("getDocumentCollection", args![FORUM_USER])?
                .call("countDocuments", args![array! { "username" => "jmikola" }])?,
        );

        assert_false(this.uow().call("isScheduledForUpdate", args![user])?);
        assert_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![user])?,
        );
        Ok(())
    });
}

#[test]
fn testFatalUpdateErrorWithNewEmbeddedDocument() {
    run(
        &TEST,
        "testFatalUpdateErrorWithNewEmbeddedDocument",
        |this| {
            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;
            user.call("setAddress", args![address])?;

            base::createFailPoint(this, args!["update"])?;

            let result = (|| -> R<()> {
                this.uow().call("commit", &[])?;
                fail("Expected exception when committing");
                Ok(())
            })();
            match result {
                Ok(()) => {}
                Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                    let e = exception(&thrown);
                    assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                    assert_same(192, e.call("getCode", &[])?);
                }
                Err(thrown) => return Err(thrown),
            }

            assert_true(this.uow().call("isScheduledForUpdate", args![user])?);
            assert_not_equals(
                array![],
                this.uow().call("getDocumentChangeSet", args![user])?,
            );
            assert_true(this.uow().call("isScheduledForInsert", args![address])?);
            assert_not_equals(
                array![],
                this.uow().call("getDocumentChangeSet", args![address])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testTransientUpdateErrorWithNewEmbeddedDocument() {
    run(
        &TEST,
        "testTransientUpdateErrorWithNewEmbeddedDocument",
        |this| {
            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;
            user.call("setAddress", args![address])?;

            base::createFailPoint(this, args!["update", true])?;

            this.uow().call("commit", &[])?;

            assert_false(this.uow().call("isScheduledForUpdate", args![user])?);
            assert_equals(
                array![],
                this.uow().call("getDocumentChangeSet", args![user])?,
            );
            assert_false(this.uow().call("isScheduledForInsert", args![address])?);
            assert_equals(
                array![],
                this.uow().call("getDocumentChangeSet", args![address])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testFatalUpdateErrorOfEmbeddedDocument() {
    run(&TEST, "testFatalUpdateErrorOfEmbeddedDocument", |this| {
        let address = new(ADDRESS, &[])?;
        address.call("setCity", args!["Olching"])?;

        let user = new(USER, &[])?;
        user.call("setUsername", args!["alcaeus"])?;
        user.call("setAddress", args![address])?;

        this.uow().call("persist", args![user])?;
        this.uow().call("commit", &[])?;

        address.call("setCity", args!["Munich"])?;

        base::createFailPoint(this, args!["update"])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                let e = exception(&thrown);
                assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                assert_same(192, e.call("getCode", &[])?);
            }
            Err(thrown) => return Err(thrown),
        }

        assert_true(this.uow().call("isScheduledForUpdate", args![user])?);
        assert_not_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![user])?,
        );
        assert_true(this.uow().call("isScheduledForUpdate", args![address])?);
        assert_not_equals(
            array![],
            this.uow().call("getDocumentChangeSet", args![address])?,
        );
        Ok(())
    });
}

#[test]
fn testTransientUpdateErrorOfEmbeddedDocument() {
    run(
        &TEST,
        "testTransientUpdateErrorOfEmbeddedDocument",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            address.call("setCity", args!["Munich"])?;

            base::createFailPoint(this, args!["update", true])?;

            this.uow().call("commit", &[])?;

            assert_false(this.uow().call("isScheduledForUpdate", args![user])?);
            assert_equals(
                array![],
                this.uow().call("getDocumentChangeSet", args![user])?,
            );
            assert_false(this.uow().call("isScheduledForUpdate", args![address])?);
            assert_equals(
                array![],
                this.uow().call("getDocumentChangeSet", args![address])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testFatalUpdateErrorWithRemovedEmbeddedDocument() {
    run(
        &TEST,
        "testFatalUpdateErrorWithRemovedEmbeddedDocument",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            user.call("removeAddress", &[])?;

            base::createFailPoint(this, args!["update"])?;

            let result = (|| -> R<()> {
                this.uow().call("commit", &[])?;
                fail("Expected exception when committing");
                Ok(())
            })();
            match result {
                Ok(()) => {}
                Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                    let e = exception(&thrown);
                    assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                    assert_same(192, e.call("getCode", &[])?);
                }
                Err(thrown) => return Err(thrown),
            }

            assert_true(this.uow().call("isScheduledForUpdate", args![user])?);
            assert_not_equals(
                array![],
                this.uow().call("getDocumentChangeSet", args![user])?,
            );
            assert_true(this.uow().call("isScheduledForDelete", args![address])?);

            // As $address is orphaned after changeset computation, it is removed from the identity map
            assert_false(this.uow().call("isInIdentityMap", args![address])?);
            Ok(())
        },
    );
}

#[test]
fn testTransientUpdateErrorWithRemovedEmbeddedDocument() {
    run(
        &TEST,
        "testTransientUpdateErrorWithRemovedEmbeddedDocument",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            user.call("removeAddress", &[])?;

            base::createFailPoint(this, args!["update", true])?;

            this.uow().call("commit", &[])?;

            assert_false(this.uow().call("isScheduledForUpdate", args![user])?);
            assert_equals(
                array![],
                this.uow().call("getDocumentChangeSet", args![user])?,
            );
            assert_false(this.uow().call("isScheduledForDelete", args![address])?);
            assert_false(this.uow().call("isInIdentityMap", args![address])?);
            Ok(())
        },
    );
}

#[test]
fn testFatalDeleteErrorWithEmbeddedDocument() {
    run(&TEST, "testFatalDeleteErrorWithEmbeddedDocument", |this| {
        let address = new(ADDRESS, &[])?;
        address.call("setCity", args!["Olching"])?;

        let user = new(USER, &[])?;
        user.call("setUsername", args!["alcaeus"])?;
        user.call("setAddress", args![address])?;

        this.uow().call("persist", args![user])?;
        this.uow().call("commit", &[])?;

        this.uow().call("remove", args![user])?;

        base::createFailPoint(this, args!["delete"])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {
                let e = exception(&thrown);
                assert_instance_of(BULK_WRITE_EXCEPTION, &e);
                assert_same(192, e.call("getCode", &[])?);
            }
            Err(thrown) => return Err(thrown),
        }

        // The document still exists, the deletion is still scheduled
        assert_same(
            1,
            this.dm()
                .call("getDocumentCollection", args![USER])?
                .call("countDocuments", args![array! { "username" => "alcaeus" }])?,
        );

        assert_true(this.uow().call("isScheduledForDelete", args![user])?);
        assert_true(this.uow().call("isScheduledForDelete", args![address])?);
        Ok(())
    });
}

#[test]
fn testTransientDeleteErrorWithEmbeddedDocument() {
    run(
        &TEST,
        "testTransientDeleteErrorWithEmbeddedDocument",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            this.uow().call("remove", args![user])?;

            base::createFailPoint(this, args!["delete", true])?;

            this.uow().call("commit", &[])?;

            assert_same(
                0,
                this.dm()
                    .call("getDocumentCollection", args![USER])?
                    .call("countDocuments", args![array! { "username" => "alcaeus" }])?,
            );

            assert_false(this.uow().call("isScheduledForDelete", args![address])?);
            assert_false(this.uow().call("isScheduledForDelete", args![user])?);
            Ok(())
        },
    );
}

#[test]
fn testTransientErrorPreservesCollectionChangesets() {
    run(
        &TEST,
        "testTransientErrorPreservesCollectionChangesets",
        |this| {
            // Create a dummy user so that we later have a user to remove
            let foo_user = new(USER, &[])?;
            foo_user.call("setUsername", args!["foo"])?;
            this.uow().call("persist", args![foo_user])?;
            this.uow().call("commit", &[])?;

            // Create a new user with a collection update
            let alcaeus = new(USER, &[])?;

            // Set an identifier to force an upsert, which causes separate queries
            // for collection updates
            alcaeus.call("setId", args![new(OBJECT_ID, &[])?])?;
            alcaeus.call("setUsername", args!["alcaeus"])?;
            alcaeus
                .call("getPhonenumbers", &[])?
                .call("add", args![new(PHONENUMBER, args!["12345"])?])?;
            this.uow().call("persist", args![alcaeus])?;

            // Remove fooUser and create a transient failpoint to force the deletion
            // to fail. This exposes the issue with collections
            this.uow().call("remove", args![foo_user])?;
            base::createFailPoint(this, args!["delete", true])?;

            this.uow().call("commit", &[])?;

            this.dm().call("clear", &[])?;
            let check = this
                .dm()
                .call("find", args![USER, alcaeus.call("getId", &[])?])?;
            assert_not_null(&check);
            assert_count(1, check.call("getPhonenumbers", &[])?);
            Ok(())
        },
    );
}

// Create a document manager with a single host to ensure failpoints target the correct server
fn createTestDocumentManager(this: &Case, _: &[Value]) -> R {
    let config = getConfiguration(this, &[])?;
    let client = new(
        CLIENT,
        args![
            base::getUri(this, args![false])?,
            array![],
            array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
        ],
    )?;

    call_static(DOCUMENT_MANAGER, "create", args![client, config])
}

fn getConfiguration(this: &Case, _: &[Value]) -> R {
    let configuration = base::getConfiguration(this, &[])?;
    configuration.call("setUseTransactionalFlush", args![true])?;

    Ok(configuration.clone())
}

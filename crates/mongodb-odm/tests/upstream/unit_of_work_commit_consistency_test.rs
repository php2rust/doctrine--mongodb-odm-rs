//! Upstream: doctrine/mongodb-odm tests/Tests/UnitOfWorkCommitConsistencyTest.php

use crate::php::{test_case as base, *};

const FORUM_USER: &str = "Documents\\ForumUser";
const FRIEND_USER: &str = "Documents\\FriendUser";
const THROWABLE: &str = "Throwable";
const USER: &str = "Documents\\User";
const ADDRESS: &str = "Documents\\Address";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const CLIENT: &str = "MongoDB\\Client";
const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\UnitOfWorkCommitConsistencyTest",
    document_manager: createTestDocumentManager,
    allows_transactions: false,
    ..TestClass::BASE
};

#[test]
fn testInsertErrorKeepsFailingInsertions() {
    run(&TEST, "testInsertErrorKeepsFailingInsertions", |this| {
        let first_user = new(FORUM_USER, &[])?;
        first_user.set("username", "alcaeus")?;
        this.uow().call("persist", args![first_user])?;

        let second_user = new(FORUM_USER, &[])?;
        second_user.set("username", "jmikola")?;
        this.uow().call("persist", args![second_user])?;

        let friend_user = new(FRIEND_USER, args!["GromNaN"])?;
        this.uow().call("persist", args![friend_user])?;

        // Add failpoint to let the first insert command fail. This affects the ForumUser documents
        base::createFailpoint(this, args!["insert"])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
            Err(thrown) => return Err(thrown),
        }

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
fn testInsertErrorKeepsFailingInsertionsForDocumentClass() {
    run(
        &TEST,
        "testInsertErrorKeepsFailingInsertionsForDocumentClass",
        |this| {
            // Create a unique index on the collection to let the second document fail, as using a fail point would also
            // affect the first document.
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
                Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
                Err(thrown) => return Err(thrown),
            }

            // One user inserted, the second insert failed, the last was skipped
            assert_same(
                1,
                this.dm()
                    .call("getDocumentCollection", args![FORUM_USER])?
                    .call("countDocuments", &[])?,
            );

            // Wrong behaviour: user was saved and should no longer be scheduled for insertion
            assert_true(this.uow().call("isScheduledForInsert", args![first_user])?);

            // Wrong behaviour: changeset should be empty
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
        },
    );
}

#[test]
fn testInsertErrorWithEmbeddedDocumentKeepsInsertions() {
    run(
        &TEST,
        "testInsertErrorWithEmbeddedDocumentKeepsInsertions",
        |this| {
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
                Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
                Err(thrown) => return Err(thrown),
            }

            // First document inserted, second failed due to index error
            assert_same(1, collection.call("countDocuments", &[])?);

            // Wrong behaviour: document should no longer be scheduled and changeset should be cleared
            assert_true(this.uow().call("isScheduledForInsert", args![first_user])?);
            assert_not_equals(
                array![],
                this.uow().call("getDocumentChangeSet", args![first_user])?,
            );

            // Wrong behaviour: document should no longer be scheduled for insertion and changeset cleared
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
        },
    );
}

#[test]
fn testUpsertErrorDropsFailingUpserts() {
    run(&TEST, "testUpsertErrorDropsFailingUpserts", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("id", new(OBJECT_ID, &[])?)?;

        // Specifying an identifier makes this an upsert
        user.set("username", "alcaeus")?;
        this.uow().call("persist", args![user])?;

        base::createFailpoint(this, args!["update"])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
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
fn testUpdateErrorKeepsFailingUpdate() {
    run(&TEST, "testUpdateErrorKeepsFailingUpdate", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("username", "alcaeus")?;
        this.uow().call("persist", args![user])?;
        this.uow().call("commit", &[])?;

        user.set("username", "jmikola")?;

        // Make sure update command fails once
        base::createFailpoint(this, args!["update"])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
            Err(thrown) => return Err(thrown),
        }

        // The update is kept, user data is not changed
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
fn testUpdateErrorWithNewEmbeddedDocumentKeepsFailingChangeset() {
    run(
        &TEST,
        "testUpdateErrorWithNewEmbeddedDocumentKeepsFailingChangeset",
        |this| {
            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;
            user.call("setAddress", args![address])?;

            base::createFailpoint(this, args!["update"])?;

            let result = (|| -> R<()> {
                this.uow().call("commit", &[])?;
                fail("Expected exception when committing");
                Ok(())
            })();
            match result {
                Ok(()) => {}
                Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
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
fn testUpdateWithNewEmbeddedDocumentClearsChangesets() {
    run(
        &TEST,
        "testUpdateWithNewEmbeddedDocumentClearsChangesets",
        |this| {
            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;
            user.call("setAddress", args![address])?;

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
fn testUpdateErrorWithEmbeddedDocumentKeepsFailingChangeset() {
    run(
        &TEST,
        "testUpdateErrorWithEmbeddedDocumentKeepsFailingChangeset",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            address.call("setCity", args!["Munich"])?;

            base::createFailpoint(this, args!["update"])?;

            let result = (|| -> R<()> {
                this.uow().call("commit", &[])?;
                fail("Expected exception when committing");
                Ok(())
            })();
            match result {
                Ok(()) => {}
                Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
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
        },
    );
}

#[test]
fn testUpdateWithEmbeddedDocumentClearsChangesets() {
    run(
        &TEST,
        "testUpdateWithEmbeddedDocumentClearsChangesets",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            address.call("setCity", args!["Munich"])?;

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
fn testUpdateErrorWithRemovedEmbeddedDocumentKeepsFailingChangeset() {
    run(
        &TEST,
        "testUpdateErrorWithRemovedEmbeddedDocumentKeepsFailingChangeset",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            user.call("removeAddress", &[])?;

            base::createFailpoint(this, args!["update"])?;

            let result = (|| -> R<()> {
                this.uow().call("commit", &[])?;
                fail("Expected exception when committing");
                Ok(())
            })();
            match result {
                Ok(()) => {}
                Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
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
fn testUpdateWithRemovedEmbeddedDocumentClearsChangesets() {
    run(
        &TEST,
        "testUpdateWithRemovedEmbeddedDocumentClearsChangesets",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            user.call("removeAddress", &[])?;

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
fn testDeleteErrorKeepsFailingDelete() {
    run(&TEST, "testDeleteErrorKeepsFailingDelete", |this| {
        let user = new(FORUM_USER, &[])?;
        user.set("username", "alcaeus")?;
        this.uow().call("persist", args![user])?;
        this.uow().call("commit", &[])?;

        this.uow().call("remove", args![user])?;

        // Make sure delete command fails once
        base::createFailpoint(this, args!["delete"])?;

        let result = (|| -> R<()> {
            this.uow().call("commit", &[])?;
            fail("Expected exception when committing");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
            Err(thrown) => return Err(thrown),
        }

        // The document still exists, the deletion is still scheduled
        assert_same(
            1,
            this.dm()
                .call("getDocumentCollection", args![FORUM_USER])?
                .call("countDocuments", args![array! { "username" => "alcaeus" }])?,
        );

        assert_true(this.uow().call("isScheduledForDelete", args![user])?);
        Ok(())
    });
}

#[test]
fn testDeleteErrorWithEmbeddedDocumentKeepsChangeset() {
    run(
        &TEST,
        "testDeleteErrorWithEmbeddedDocumentKeepsChangeset",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            this.uow().call("remove", args![user])?;

            // Make sure delete command fails once
            base::createFailpoint(this, args!["delete"])?;

            let result = (|| -> R<()> {
                this.uow().call("commit", &[])?;
                fail("Expected exception when committing");
                Ok(())
            })();
            match result {
                Ok(()) => {}
                Err(thrown) if thrown_is(&thrown, THROWABLE) => {}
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
        },
    );
}

#[test]
fn testDeleteWithEmbeddedDocumentClearsChangeset() {
    run(
        &TEST,
        "testDeleteWithEmbeddedDocumentClearsChangeset",
        |this| {
            let address = new(ADDRESS, &[])?;
            address.call("setCity", args!["Olching"])?;

            let user = new(USER, &[])?;
            user.call("setUsername", args!["alcaeus"])?;
            user.call("setAddress", args![address])?;

            this.uow().call("persist", args![user])?;
            this.uow().call("commit", &[])?;

            this.uow().call("remove", args![user])?;

            this.uow().call("commit", &[])?;

            assert_same(
                0,
                this.dm()
                    .call("getDocumentCollection", args![USER])?
                    .call("countDocuments", args![array! { "username" => "alcaeus" }])?,
            );

            assert_false(this.uow().call("isScheduledForDelete", args![user])?);
            assert_false(this.uow().call("isScheduledForDelete", args![address])?);
            Ok(())
        },
    );
}

// Create a document manager with a single host to ensure failpoints target the correct server
fn createTestDocumentManager(this: &Case, _: &[Value]) -> R {
    let config = this.call("getConfiguration", &[])?;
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

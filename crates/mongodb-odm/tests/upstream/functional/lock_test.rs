//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/LockTest.php

use crate::php::*;

const LOCK_INT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\LockInt";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const LOCK_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\LockException";
const LOCK_DATE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\LockDate";
const LOCK_DATE_IMMUTABLE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\LockDateImmutable";
const LOCK_DECIMAL128: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\LockDecimal128";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const DECIMAL128: &str = "MongoDB\\BSON\\Decimal128";
const LOCK_MODE_OPTIMISTIC: i64 = 1;
const USER: &str = "Documents\\User";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const LOCK_MODE_PESSIMISTIC_WRITE: i64 = 4;
const LOCK_MODE_PESSIMISTIC_READ: i64 = 2;
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
const INVALID_LOCK_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\InvalidLockDocument";
const INVALID_VERSION_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\InvalidVersionDocument";
const ISSUE: &str = "Documents\\Issue";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const ABSTRACT_VERSION_BASE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AbstractVersionBase";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(ABSTRACT_VERSION_BASE)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("title").attribute("Field", named! { r#type: "string" }))
        .property(
            property("locked")
                .attribute("Lock", named! {})
                .attribute("Field", named! { r#type: "int" }),
        )
        .property(property("issues").attribute("EmbedMany", named! { targetDocument: ISSUE }))
        .property(property("version"))
        .method("__construct", |this, a| {
            let title = param(a, 0);
            this.set("issues", new(ARRAY_COLLECTION, &[])?)?;
            this.set("title", &title)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getTitle", |this, _| this.get("title"))
        .method("getVersion", |this, _| this.get("version"))
        .declare();
    class(LOCK_INT)
        .extends(ABSTRACT_VERSION_BASE)
        .attribute("Document", named! {})
        .property(
            property("version")
                .attribute("Version", named! {})
                .attribute("Field", named! { r#type: "int" }),
        )
        .declare();
    class(LOCK_DATE)
        .extends(ABSTRACT_VERSION_BASE)
        .attribute("Document", named! {})
        .property(
            property("version")
                .attribute("Version", named! {})
                .attribute("Field", named! { r#type: "date" }),
        )
        .declare();
    class(LOCK_DATE_IMMUTABLE)
        .extends(ABSTRACT_VERSION_BASE)
        .attribute("Document", named! {})
        .property(
            property("version")
                .attribute("Version", named! {})
                .attribute("Field", named! { r#type: "date_immutable" }),
        )
        .declare();
    class(LOCK_DECIMAL128)
        .extends(ABSTRACT_VERSION_BASE)
        .attribute("Document", named! {})
        .property(
            property("version")
                .attribute("Version", named! {})
                .attribute("Field", named! { r#type: "decimal128" }),
        )
        .declare();
    class(INVALID_LOCK_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("lock")
                .attribute("Lock", named! {})
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
    class(INVALID_VERSION_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("version")
                .attribute("Version", named! {})
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\LockTest",
    ..TestClass::BASE
};

#[test]
fn testOptimisticLockIntSetInitialVersion() {
    run(&TEST, "testOptimisticLockIntSetInitialVersion", |this| {
        let article = new(LOCK_INT, args!["Test LockInt"])?;
        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        assert_equals(1, article.get("version")?);

        article.set("title", "test")?;
        this.dm().call("flush", &[])?;

        assert_equals(2, article.get("version")?);
        Ok(())
    });
}

#[test]
fn testOptimisticLockIntSetInitialVersionOnUpsert() {
    run(
        &TEST,
        "testOptimisticLockIntSetInitialVersionOnUpsert",
        |this| {
            let id = new(OBJECT_ID, &[])?;

            let article = new(LOCK_INT, args!["Test LockInt"])?;
            article.set("id", &id)?;

            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;

            assert_same(&id, article.get("id")?);
            assert_equals(1, article.get("version")?);

            article.set("title", "test")?;
            this.dm().call("flush", &[])?;

            assert_equals(2, article.get("version")?);
            Ok(())
        },
    );
}

#[test]
fn testOptimisticLockingIntThrowsException() {
    run(&TEST, "testOptimisticLockingIntThrowsException", |this| {
        let article = new(LOCK_INT, args!["Test LockInt"])?;
        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        // Manually change the version so the next code will cause an exception
        this.dm()
            .call("getDocumentCollection", args![get_class(args![article])?])?
            .call(
                "updateOne",
                args![
                    array! { "_id" => new(OBJECT_ID, args![article.get("id")?])? },
                    array! { "$set" => array! { "version" => 5 } }
                ],
            )?;

        // Now lets change a property and try and save it again
        article.set("title", "ok")?;
        expect_exception(LOCK_EXCEPTION).thrown_by(|| {
            this.dm().call("flush", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testMultipleFlushesDoIncrementalUpdates() {
    run(&TEST, "testMultipleFlushesDoIncrementalUpdates", |this| {
        let mut i = Value::Null;
        let test = new(LOCK_INT, &[])?;

        {
            i = 0.to_value();
            while ops::compare(&i.clone(), &5.to_value()).is_lt() {
                test.set("title", format!("test{}", text(&i)))?;
                this.dm().call("persist", args![test])?;
                this.dm().call("flush", &[])?;

                assert_is_int(test.call("getVersion", &[])?);
                assert_equals(
                    ops::add(&i.clone(), &1.to_value())?,
                    test.call("getVersion", &[])?,
                );
                i = ops::add(&i.clone(), &Value::Int(1))?;
            }
        }
        Ok(())
    });
}

#[test]
fn testLockDateSetsDefaultValue() {
    run(&TEST, "testLockDateSetsDefaultValue", |this| {
        let test = new(LOCK_DATE, &[])?;
        test.set("title", "Testing")?;

        assert_null(test.get("version")?);

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;

        let date1 = test.get("version")?;

        assert_instance_of("DateTime", &date1);

        test.set("title", "changed")?;
        this.dm().call("flush", &[])?;

        assert_not_same(&date1, test.get("version")?);

        test;
        return Ok(());
        Ok(())
    });
}

#[test]
fn testLockDateImmutableSetsDefaultValue() {
    run(&TEST, "testLockDateImmutableSetsDefaultValue", |this| {
        let test = new(LOCK_DATE_IMMUTABLE, &[])?;
        test.set("title", "Testing")?;

        assert_null(test.get("version")?);

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;

        let date1 = test.get("version")?;

        assert_instance_of("DateTimeImmutable", &date1);

        test.set("title", "changed")?;
        this.dm().call("flush", &[])?;

        assert_not_same(&date1, test.get("version")?);

        test;
        return Ok(());
        Ok(())
    });
}

#[test]
fn testLockDecimal128SetsDefaultValue() {
    run(&TEST, "testLockDecimal128SetsDefaultValue", |this| {
        let test = new(LOCK_DECIMAL128, &[])?;
        test.set("title", "Testing")?;

        assert_null(test.get("version")?);

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;

        let version = test.get("version")?;

        assert_same("1", &version);

        test.set("title", "changed")?;
        this.dm().call("flush", &[])?;

        assert_not_same(&version, test.get("version")?);

        test;
        return Ok(());
        Ok(())
    });
}

#[test]
fn testLockDateSetsDefaultValueOnUpsert() {
    run(&TEST, "testLockDateSetsDefaultValueOnUpsert", |this| {
        let id = new(OBJECT_ID, &[])?;

        let test = new(LOCK_DATE, &[])?;
        test.set("title", "Testing")?;
        test.set("id", &id)?;

        assert_null(test.get("version")?);

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;

        let date1 = test.get("version")?;

        assert_same(&id, test.get("id")?);
        assert_instance_of("DateTime", &date1);

        test.set("title", "changed")?;
        this.dm().call("flush", &[])?;

        assert_not_same(&date1, test.get("version")?);

        test;
        return Ok(());
        Ok(())
    });
}

#[test]
fn testLockDateImmutableSetsDefaultValueOnUpsert() {
    run(
        &TEST,
        "testLockDateImmutableSetsDefaultValueOnUpsert",
        |this| {
            let id = new(OBJECT_ID, &[])?;

            let test = new(LOCK_DATE_IMMUTABLE, &[])?;
            test.set("title", "Testing")?;
            test.set("id", &id)?;

            assert_null(test.get("version")?);

            this.dm().call("persist", args![test])?;
            this.dm().call("flush", &[])?;

            let date1 = test.get("version")?;

            assert_same(&id, test.get("id")?);
            assert_instance_of("DateTimeImmutable", &date1);

            test.set("title", "changed")?;
            this.dm().call("flush", &[])?;

            assert_not_same(&date1, test.get("version")?);

            test;
            return Ok(());
            Ok(())
        },
    );
}

#[test]
fn testLockDecimal128SetsDefaultValueOnUpsert() {
    run(
        &TEST,
        "testLockDecimal128SetsDefaultValueOnUpsert",
        |this| {
            let id = new(OBJECT_ID, &[])?;

            let test = new(LOCK_DECIMAL128, &[])?;
            test.set("title", "Testing")?;
            test.set("id", &id)?;

            assert_null(test.get("version")?);

            this.dm().call("persist", args![test])?;
            this.dm().call("flush", &[])?;

            let version = test.get("version")?;

            assert_same(&id, test.get("id")?);
            assert_same("1", &version);

            test.set("title", "changed")?;
            this.dm().call("flush", &[])?;

            assert_not_same(&version, test.get("version")?);

            test;
            return Ok(());
            Ok(())
        },
    );
}

#[test]
fn testLockDateThrowsException() {
    run(&TEST, "testLockDateThrowsException", |this| {
        let article = new(LOCK_DATE, args!["Test LockInt"])?;
        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        // Manually change the version so the next code will cause an exception
        this.dm().call("getDocumentCollection", args![get_class(args![article])?])?.call("updateOne", args![array! { "_id" => new(OBJECT_ID, args![article.get("id")?])? }, array! { "$set" => array! { "version" => new(UTC_DATE_TIME, args![ops::add(&ops::mul(&time(&[])?, &1000.to_value())?, &600.to_value())?])? } }])?;

        // Now lets change a property and try and save it again
        article.set("title", "ok")?;
        expect_exception(LOCK_EXCEPTION).thrown_by(|| {
            this.dm().call("flush", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testLockDateImmutableThrowsException() {
    run(&TEST, "testLockDateImmutableThrowsException", |this| {
        let article = new(LOCK_DATE_IMMUTABLE, args!["Test LockInt"])?;
        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        // Manually change the version so the next code will cause an exception
        this.dm().call("getDocumentCollection", args![get_class(args![article])?])?.call("updateOne", args![array! { "_id" => new(OBJECT_ID, args![article.get("id")?])? }, array! { "$set" => array! { "version" => new(UTC_DATE_TIME, args![ops::add(&ops::mul(&time(&[])?, &1000.to_value())?, &600.to_value())?])? } }])?;

        // Now lets change a property and try and save it again
        article.set("title", "ok")?;
        expect_exception(LOCK_EXCEPTION).thrown_by(|| {
            this.dm().call("flush", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testLockDecimal128ThrowsException() {
    run(&TEST, "testLockDecimal128ThrowsException", |this| {
        let article = new(LOCK_DECIMAL128, args!["Test LockDecimal128"])?;
        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        // Manually change the version so the next code will cause an exception
        this.dm()
            .call("getDocumentCollection", args![get_class(args![article])?])?
            .call(
                "updateOne",
                args![
                    array! { "_id" => new(OBJECT_ID, args![article.get("id")?])? },
                    array! { "$set" => array! { "version" => new(DECIMAL128, args!["3"])? } }
                ],
            )?;

        // Now lets change a property and try and save it again
        article.set("title", "ok")?;
        expect_exception(LOCK_EXCEPTION).thrown_by(|| {
            this.dm().call("flush", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testLockVersionedDocument() {
    run(&TEST, "testLockVersionedDocument", |this| {
        let article = new(LOCK_INT, &[])?;
        article.set("title", "my article")?;

        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        this.dm().call(
            "lock",
            args![article, LOCK_MODE_OPTIMISTIC, article.get("version")?],
        )?;
        Ok(())
    });
}

#[test]
fn testLockVersionedDocumentMissmatchThrowsException() {
    run(
        &TEST,
        "testLockVersionedDocumentMissmatchThrowsException",
        |this| {
            let article = new(LOCK_INT, &[])?;
            article.set("title", "my article")?;

            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;
            expect_exception(LOCK_EXCEPTION).thrown_by(|| {
                this.dm().call(
                    "lock",
                    args![
                        article,
                        LOCK_MODE_OPTIMISTIC,
                        ops::add(&article.get("version")?, &1.to_value())?
                    ],
                )?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testLockUnversionedDocumentThrowsException() {
    run(
        &TEST,
        "testLockUnversionedDocumentThrowsException",
        |this| {
            let user = new(USER, &[])?;
            user.call("setUsername", args!["test"])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            expect_exception(LOCK_EXCEPTION)
                .message("Document Documents\\User is not versioned.")
                .thrown_by(|| {
                    this.dm().call("lock", args![user, LOCK_MODE_OPTIMISTIC])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testLockUnmanagedDocumentThrowsException() {
    run(&TEST, "testLockUnmanagedDocumentThrowsException", |this| {
        let article = new(LOCK_INT, &[])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION)
            .message("Document is not MANAGED.")
            .thrown_by(|| {
                this.dm().call(
                    "lock",
                    args![
                        article,
                        LOCK_MODE_OPTIMISTIC,
                        ops::add(&article.get("version")?, &1.to_value())?
                    ],
                )?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testLockPessimisticWrite() {
    run(&TEST, "testLockPessimisticWrite", |this| {
        let article = new(LOCK_INT, &[])?;
        article.set("title", "my article")?;

        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        this.dm()
            .call("lock", args![article, LOCK_MODE_PESSIMISTIC_WRITE])?;

        let check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![article])?])?
            .call("findOne", &[])?;
        assert_equals(LOCK_MODE_PESSIMISTIC_WRITE, check.at("locked")?);
        Ok(())
    });
}

#[test]
fn testLockPessimisticRead() {
    run(&TEST, "testLockPessimisticRead", |this| {
        let article = new(LOCK_INT, &[])?;
        article.set("title", "my article")?;

        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        this.dm()
            .call("lock", args![article, LOCK_MODE_PESSIMISTIC_READ])?;

        let check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![article])?])?
            .call("findOne", &[])?;
        assert_equals(LOCK_MODE_PESSIMISTIC_READ, check.at("locked")?);
        Ok(())
    });
}

#[test]
fn testUnlock() {
    run(&TEST, "testUnlock", |this| {
        let article = new(LOCK_INT, &[])?;
        article.set("title", "my article")?;

        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        this.dm()
            .call("lock", args![article, LOCK_MODE_PESSIMISTIC_READ])?;

        let mut check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![article])?])?
            .call("findOne", &[])?;
        assert_equals(LOCK_MODE_PESSIMISTIC_READ, check.at("locked")?);
        assert_equals(LOCK_MODE_PESSIMISTIC_READ, article.get("locked")?);

        this.dm().call("unlock", args![article])?;

        check = this
            .dm()
            .call("getDocumentCollection", args![get_class(args![article])?])?
            .call("findOne", &[])?;
        assert_array_not_has_key("locked", &check);
        assert_null(article.get("locked")?);
        Ok(())
    });
}

#[test]
fn testPessimisticReadLockThrowsExceptionOnRemove() {
    run(
        &TEST,
        "testPessimisticReadLockThrowsExceptionOnRemove",
        |this| {
            let article = new(LOCK_INT, &[])?;
            article.set("title", "my article")?;

            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;

            let coll = this.dm().call("getDocumentCollection", args![LOCK_INT])?;
            coll.call(
                "replaceOne",
                args![
                    array! { "_id" => new(OBJECT_ID, args![article.get("id")?])? },
                    array! { "locked" => LOCK_MODE_PESSIMISTIC_READ }
                ],
            )?;
            expect_exception(LOCK_EXCEPTION).thrown_by(|| {
                this.dm().call("remove", args![article])?;
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testPessimisticReadLockThrowsExceptionOnUpdate() {
    run(
        &TEST,
        "testPessimisticReadLockThrowsExceptionOnUpdate",
        |this| {
            let article = new(LOCK_INT, &[])?;
            article.set("title", "my article")?;

            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;

            let coll = this.dm().call("getDocumentCollection", args![LOCK_INT])?;
            coll.call(
                "replaceOne",
                args![
                    array! { "_id" => new(OBJECT_ID, args![article.get("id")?])? },
                    array! { "locked" => LOCK_MODE_PESSIMISTIC_READ }
                ],
            )?;
            expect_exception(LOCK_EXCEPTION).thrown_by(|| {
                article.set("title", "changed")?;
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testPessimisticWriteLockThrowExceptionOnRemove() {
    run(
        &TEST,
        "testPessimisticWriteLockThrowExceptionOnRemove",
        |this| {
            let article = new(LOCK_INT, &[])?;
            article.set("title", "my article")?;

            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;

            let coll = this.dm().call("getDocumentCollection", args![LOCK_INT])?;
            coll.call(
                "replaceOne",
                args![
                    array! { "_id" => new(OBJECT_ID, args![article.get("id")?])? },
                    array! { "locked" => LOCK_MODE_PESSIMISTIC_WRITE }
                ],
            )?;
            expect_exception(LOCK_EXCEPTION).thrown_by(|| {
                this.dm().call("remove", args![article])?;
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testPessimisticWriteLockThrowExceptionOnUpdate() {
    run(
        &TEST,
        "testPessimisticWriteLockThrowExceptionOnUpdate",
        |this| {
            let article = new(LOCK_INT, &[])?;
            article.set("title", "my article")?;

            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;

            let coll = this.dm().call("getDocumentCollection", args![LOCK_INT])?;
            coll.call(
                "replaceOne",
                args![
                    array! { "_id" => new(OBJECT_ID, args![article.get("id")?])? },
                    array! { "locked" => LOCK_MODE_PESSIMISTIC_WRITE }
                ],
            )?;
            expect_exception(LOCK_EXCEPTION).thrown_by(|| {
                article.set("title", "changed")?;
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testPessimisticWriteLockThrowExceptionOnRead() {
    run(
        &TEST,
        "testPessimisticWriteLockThrowExceptionOnRead",
        |this| {
            let mut article = new(LOCK_INT, &[])?;
            article.set("title", "my article")?;

            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;

            let coll = this.dm().call("getDocumentCollection", args![LOCK_INT])?;
            coll.call(
                "replaceOne",
                args![
                    array! { "_id" => new(OBJECT_ID, args![article.get("id")?])? },
                    array! { "locked" => LOCK_MODE_PESSIMISTIC_WRITE }
                ],
            )?;
            expect_exception(LOCK_EXCEPTION).thrown_by(|| {
                this.dm().call("clear", &[])?;
                article = this
                    .dm()
                    .call("find", args![LOCK_INT, article.get("id")?])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testPessimisticReadLockFunctional() {
    run(&TEST, "testPessimisticReadLockFunctional", |this| {
        let article = new(LOCK_INT, &[])?;
        article.set("title", "my article")?;

        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        this.dm()
            .call("lock", args![article, LOCK_MODE_PESSIMISTIC_READ])?;

        article.set("title", "test")?;
        this.dm().call("flush", &[])?;

        let check = this
            .dm()
            .call("getDocumentCollection", args![LOCK_INT])?
            .call("findOne", &[])?;
        assert_equals(2, check.at("version")?);
        assert_array_not_has_key("locked", &check);
        assert_equals("test", check.at("title")?);
        Ok(())
    });
}

#[test]
fn testPessimisticWriteLockFunctional() {
    run(&TEST, "testPessimisticWriteLockFunctional", |this| {
        let article = new(LOCK_INT, &[])?;
        article.set("title", "my article")?;

        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        this.dm()
            .call("lock", args![article, LOCK_MODE_PESSIMISTIC_WRITE])?;

        article.set("title", "test")?;
        this.dm().call("flush", &[])?;

        let check = this
            .dm()
            .call("getDocumentCollection", args![LOCK_INT])?
            .call("findOne", &[])?;
        assert_equals(2, check.at("version")?);
        assert_array_not_has_key("locked", &check);
        assert_equals("test", check.at("title")?);
        Ok(())
    });
}

#[test]
fn testInvalidLockDocument() {
    run(&TEST, "testInvalidLockDocument", |this| {
        expect_exception(MONGO_DB_EXCEPTION)
            .message("Invalid lock field type string. Lock field must be int.")
            .thrown_by(|| {
                this.dm()
                    .call("getClassMetadata", args![INVALID_LOCK_DOCUMENT])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testInvalidVersionDocument() {
    run(&TEST, "testInvalidVersionDocument", |this| {
        expect_exception(MONGO_DB_EXCEPTION)
            .message("Type string does not implement Versionable interface.")
            .thrown_by(|| {
                this.dm()
                    .call("getClassMetadata", args![INVALID_VERSION_DOCUMENT])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testUpdatingCollectionRespectsVersionNumber() {
    run(
        &TEST,
        "testUpdatingCollectionRespectsVersionNumber",
        |this| {
            let d = new(LOCK_INT, args!["test"])?;
            d.get("issues")?
                .call("add", args![new(ISSUE, args!["hi", "ohai"])?])?;
            this.dm().call("persist", args![d])?;
            this.dm().call("flush", &[])?;

            // simulate another request updating document in the meantime
            this.dm()
                .call("getDocumentCollection", args![LOCK_INT])?
                .call(
                    "updateOne",
                    args![
                        array! { "_id" => new(OBJECT_ID, args![d.get("id")?])? },
                        array! { "$set" => array! { "version" => 2 } }
                    ],
                )?;

            d.get("issues")?
                .call("add", args![new(ISSUE, args!["oops", "version mismatch"])?])?;
            this.uow()
                .call("scheduleCollectionUpdate", args![d.get("issues")?])?;
            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, d.get("issues")?);
            expect_exception(LOCK_EXCEPTION).thrown_by(|| {
                this.uow()
                    .call("getCollectionPersister", &[])?
                    .call("update", args![d, array![d.get("issues")?], array![]])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testDeletingCollectionRespectsVersionNumber() {
    run(
        &TEST,
        "testDeletingCollectionRespectsVersionNumber",
        |this| {
            let d = new(LOCK_INT, args!["test"])?;
            d.get("issues")?
                .call("add", args![new(ISSUE, args!["hi", "ohai"])?])?;
            this.dm().call("persist", args![d])?;
            this.dm().call("flush", &[])?;

            // simulate another request updating document in the meantime
            this.dm()
                .call("getDocumentCollection", args![LOCK_INT])?
                .call(
                    "updateOne",
                    args![
                        array! { "_id" => new(OBJECT_ID, args![d.get("id")?])? },
                        array! { "$set" => array! { "version" => 2 } }
                    ],
                )?;

            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, d.get("issues")?);
            expect_exception(LOCK_EXCEPTION).thrown_by(|| {
                this.uow()
                    .call("getCollectionPersister", &[])?
                    .call("delete", args![d, array![d.get("issues")?], array![]])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

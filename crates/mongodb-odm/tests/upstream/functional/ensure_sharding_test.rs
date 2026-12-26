//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/EnsureShardingTest.php

use crate::php::{test_case as base, *};

const SHARDED_ONE: &str = "Documents\\Sharded\\ShardedOne";
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
const SHARDED_ONE_WITH_DIFFERENT_KEY: &str = "Documents\\Sharded\\ShardedOneWithDifferentKey";
const SHARDED_BY_USER: &str = "Documents\\Sharded\\ShardedByUser";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EnsureShardingTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    base::skipTestIfNotSharded(this, args![SHARDED_ONE])?;
    Ok(Value::Null)
}

#[test]
fn testEnsureShardingForNewCollection() {
    run(&TEST, "testEnsureShardingForNewCollection", |this| {
        let class_value = SHARDED_ONE.to_value();
        this.dm()
            .call("getSchemaManager", &[])?
            .call("ensureDocumentIndexes", args![class_value])?;
        this.dm()
            .call("getSchemaManager", &[])?
            .call("ensureDocumentSharding", args![class_value])?;

        let collection = this
            .dm()
            .call("getDocumentCollection", args![class_value])?;
        let indexes = iterator_to_array(args![collection.call("listIndexes", &[])?])?;
        let stats = this
            .dm()
            .call("getDocumentDatabase", args![class_value])?
            .call(
                "command",
                args![
                    array! { "collstats" => collection.call("getCollectionName", &[])? },
                    array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
                ],
            )?
            .call("toArray", &[])?
            .at(0)?;

        assert_count(2, &indexes);
        assert_same(array! { "k" => 1 }, indexes.at(1)?.at("key")?);
        assert_true(stats.at("sharded")?);
        Ok(())
    });
}

#[test]
fn testEnsureShardingForNewCollectionWithoutCreatingIndexes() {
    run(
        &TEST,
        "testEnsureShardingForNewCollectionWithoutCreatingIndexes",
        |this| {
            let class_value = SHARDED_ONE.to_value();
            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentSharding", args![class_value])?;

            let collection = this
                .dm()
                .call("getDocumentCollection", args![class_value])?;
            let indexes = iterator_to_array(args![collection.call("listIndexes", &[])?])?;
            let stats = this
                .dm()
                .call("getDocumentDatabase", args![class_value])?
                .call(
                    "command",
                    args![
                        array! { "collstats" => collection.call("getCollectionName", &[])? },
                        array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
                    ],
                )?
                .call("toArray", &[])?
                .at(0)?;

            assert_count(2, &indexes);
            assert_same(array! { "k" => 1 }, indexes.at(1)?.at("key")?);
            assert_true(stats.at("sharded")?);
            Ok(())
        },
    );
}

#[test]
fn testEnsureShardingForCollectionWithDocuments() {
    run(
        &TEST,
        "testEnsureShardingForCollectionWithDocuments",
        |this| {
            let class_value = SHARDED_ONE.to_value();

            let document = new(SHARDED_ONE, &[])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentIndexes", args![class_value])?;
            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentSharding", args![class_value])?;

            let collection = this
                .dm()
                .call("getDocumentCollection", args![class_value])?;
            let stats = this
                .dm()
                .call("getDocumentDatabase", args![class_value])?
                .call(
                    "command",
                    args![
                        array! { "collstats" => collection.call("getCollectionName", &[])? },
                        array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
                    ],
                )?
                .call("toArray", &[])?
                .at(0)?;

            assert_true(stats.at("sharded")?);
            Ok(())
        },
    );
}

#[test]
fn testEnsureShardingForCollectionWithDocumentsThrowsIndexError() {
    run(
        &TEST,
        "testEnsureShardingForCollectionWithDocumentsThrowsIndexError",
        |this| {
            let class_value = SHARDED_ONE.to_value();

            let document = new(SHARDED_ONE, &[])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;
            expect_exception(MONGO_DB_EXCEPTION).message("Failed to ensure sharding for document").thrown_by(|| {
                this.dm().call("getSchemaManager", &[])?.call("ensureDocumentSharding", args![class_value])?;


                let collection = this.dm().call("getDocumentCollection", args![class_value])?;
                let stats = this.dm().call("getDocumentDatabase", args![class_value])?.call("command", args![array! { "collstats" => collection.call("getCollectionName", &[])? }, array! { "typeMap" => array! { "root" => "array", "document" => "array" } }])?.call("toArray", &[])?.at(0)?;


                assert_false(stats.at("sharded")?);
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testEnsureShardingForCollectionWithShardingEnabled() {
    run(
        &TEST,
        "testEnsureShardingForCollectionWithShardingEnabled",
        |this| {
            let class_value = SHARDED_ONE_WITH_DIFFERENT_KEY.to_value();
            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentIndexes", args![class_value])?;
            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentSharding", args![class_value])?;

            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentSharding", args![SHARDED_ONE])?;

            let collection = this
                .dm()
                .call("getDocumentCollection", args![class_value])?;
            let stats = this
                .dm()
                .call("getDocumentDatabase", args![class_value])?
                .call(
                    "command",
                    args![
                        array! { "collstats" => collection.call("getCollectionName", &[])? },
                        array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
                    ],
                )?
                .call("toArray", &[])?
                .at(0)?;

            assert_true(stats.at("sharded")?);
            Ok(())
        },
    );
}

#[test]
fn testEnsureDocumentShardingWithShardByReference() {
    run(
        &TEST,
        "testEnsureDocumentShardingWithShardByReference",
        |this| {
            let class_value = SHARDED_BY_USER.to_value();

            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentIndexes", args![class_value])?;
            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentSharding", args![class_value])?;

            let collection = this
                .dm()
                .call("getDocumentCollection", args![class_value])?;
            let stats = this
                .dm()
                .call("getDocumentDatabase", args![class_value])?
                .call(
                    "command",
                    args![
                        array! { "collstats" => collection.call("getCollectionName", &[])? },
                        array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
                    ],
                )?
                .call("toArray", &[])?
                .at(0)?;
            let indexes = iterator_to_array(args![collection.call("listIndexes", &[])?])?;

            assert_true(stats.at("sharded")?);

            assert_count(2, &indexes);
            assert_same(
                array! { "db_user.$id" => 1 },
                indexes.at(1)?.call("getKey", &[])?,
            );
            Ok(())
        },
    );
}

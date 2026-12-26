//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ShardKeyTest.php

use crate::php::{test_case as base, *};

const SHARDED_ONE: &str = "Documents\\Sharded\\ShardedOne";
const COMMAND_LOGGER: &str = "Doctrine\\ODM\\MongoDB\\APM\\CommandLogger";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ShardKeyTest",
    set_up: setUp,
    tear_down: tearDown,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    let class_value = SHARDED_ONE.to_value();
    base::skipTestIfNotSharded(this, args![class_value])?;
    let schema_manager = this.dm().call("getSchemaManager", &[])?;
    schema_manager.call("ensureDocumentSharding", args![class_value])?;

    this.set("logger", new(COMMAND_LOGGER, &[])?)?;
    this.get("logger")?.call("register", &[])?;
    Ok(Value::Null)
}

fn tearDown(this: &Case, _: &[Value]) -> R {
    if isset(|| Ok(this.get("logger")?)) {
        this.get("logger")?.call("unregister", &[])?;
    }

    base::tearDown(this, &[])?;
    Ok(Value::Null)
}

#[test]
fn testUpdateAfterSave() {
    run(&TEST, "testUpdateAfterSave", |this| {
        let mut o = new(SHARDED_ONE, &[])?;
        this.dm().call("persist", args![o])?;
        this.dm().call("flush", &[])?;

        o = this
            .dm()
            .call("find", args![get_class(args![o])?, o.get("id")?])?;

        o.set("title", "test2")?;

        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;

        let mut queries = this.get("logger")?.call("getAll", &[])?;
        let update_query = array_shift(&mut queries)?;
        assert_same("update", update_query.call("getCommandName", &[])?);

        let command = update_query.call("getCommand", &[])?;
        assert_is_array(command.get("updates")?);
        assert_count(1, command.get("updates")?);
        assert_equals(
            o.get("key")?,
            command.get("updates")?.at(0)?.get("q")?.get("k")?,
        );
        Ok(())
    });
}

#[test]
fn testUpsert() {
    run(&TEST, "testUpsert", |this| {
        let o = new(SHARDED_ONE, &[])?;
        o.set("id", new(OBJECT_ID, &[])?)?;
        this.dm().call("persist", args![o])?;
        this.dm().call("flush", &[])?;

        let mut queries = this.get("logger")?.call("getAll", &[])?;
        let upsert_query = array_shift(&mut queries)?;
        assert_same("update", upsert_query.call("getCommandName", &[])?);

        let command = upsert_query.call("getCommand", &[])?;
        assert_is_array(command.get("updates")?);
        assert_count(1, command.get("updates")?);
        assert_equals(
            o.get("key")?,
            command.get("updates")?.at(0)?.get("q")?.get("k")?,
        );
        assert_true(command.get("updates")?.at(0)?.get("upsert")?);
        Ok(())
    });
}

#[test]
fn testRemove() {
    run(&TEST, "testRemove", |this| {
        let o = new(SHARDED_ONE, &[])?;
        this.dm().call("persist", args![o])?;
        this.dm().call("flush", &[])?;

        this.dm().call("remove", args![o])?;

        this.get("logger")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;

        let mut queries = this.get("logger")?.call("getAll", &[])?;
        let remove_query = array_shift(&mut queries)?;
        assert_same("delete", remove_query.call("getCommandName", &[])?);

        let command = remove_query.call("getCommand", &[])?;
        assert_is_array(command.get("deletes")?);
        assert_count(1, command.get("deletes")?);
        assert_equals(
            o.get("key")?,
            command.get("deletes")?.at(0)?.get("q")?.get("k")?,
        );
        Ok(())
    });
}

#[test]
fn testRefresh() {
    run(&TEST, "testRefresh", |this| {
        let o = new(SHARDED_ONE, &[])?;
        this.dm().call("persist", args![o])?;
        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![o])?;

        let queries = this.get("logger")?.call("getAll", &[])?;
        let last_query = end(args![queries])?;
        assert_same("find", last_query.call("getCommandName", &[])?);

        let command = last_query.call("getCommand", &[])?;
        assert_same(1, command.get("limit")?);
        assert_equals(o.get("key")?, command.get("filter")?.get("k")?);
        Ok(())
    });
}

#[test]
fn testUpdateWithShardKeyChangeException() {
    run(&TEST, "testUpdateWithShardKeyChangeException", |this| {
        let o = new(SHARDED_ONE, &[])?;
        this.dm().call("persist", args![o])?;
        this.dm().call("flush", &[])?;

        o.set("key", "testing2")?;
        expect_exception(MONGO_DB_EXCEPTION).thrown_by(|| {
            this.dm().call("flush", &[])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testUpdateWithUpsertTrue() {
    run(&TEST, "testUpdateWithUpsertTrue", |this| {
        let o = new(SHARDED_ONE, &[])?;
        this.dm().call("persist", args![o])?;
        this.dm().call("flush", &[])?;

        o.set("key", "testing2")?;
        expect_exception(MONGO_DB_EXCEPTION).thrown_by(|| {
            this.dm()
                .call("flush", args![array! { "upsert" => true }])?;
            Ok(())
        })?;
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2310Test.php

use crate::php::*;

const GH2310_CONTAINER: &str = "Documents\\GH2310Container";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const GH2310_EMBEDDED: &str = "Documents\\GH2310Embedded";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2310Test",
    ..TestClass::BASE
};

#[test]
fn testFindWithNullableEmbeddedAfterUpsert() {
    run(&TEST, "testFindWithNullableEmbeddedAfterUpsert", |this| {
        let document = new(
            GH2310_CONTAINER,
            args![text(&new(OBJECT_ID, &[])?), Value::Null],
        )?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let repository = this.dm().call("getRepository", args![GH2310_CONTAINER])?;
        let result = repository.call("find", args![document.get("id")?])?;

        assert_instance_of(GH2310_CONTAINER, &result);
        assert_same(document.get("id")?, result.get("id")?);
        assert_null(result.get("embedded")?);
        Ok(())
    });
}

#[test]
fn testAggregatorBuilderWithNullableEmbeddedAfterUpsert() {
    run(
        &TEST,
        "testAggregatorBuilderWithNullableEmbeddedAfterUpsert",
        |this| {
            let document = new(
                GH2310_CONTAINER,
                args![text(&new(OBJECT_ID, &[])?), Value::Null],
            )?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let agg_builder = this
                .dm()
                .call("createAggregationBuilder", args![GH2310_CONTAINER])?;
            agg_builder
                .call("match", &[])?
                .call("field", args!["id"])?
                .call("equals", args![document.get("id")?])?;
            let result = agg_builder
                .call("hydrate", args![GH2310_CONTAINER])?
                .call("getAggregation", &[])?
                .call("getIterator", &[])?
                .call("current", &[])?;

            assert_instance_of(GH2310_CONTAINER, &result);
            assert_same(document.get("id")?, result.get("id")?);
            assert_null(result.get("embedded")?);
            Ok(())
        },
    );
}

#[test]
fn testFindWithNullableEmbeddedAfterInsert() {
    run(&TEST, "testFindWithNullableEmbeddedAfterInsert", |this| {
        let document = new(GH2310_CONTAINER, args![Value::Null, Value::Null])?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;

        let repository = this.dm().call("getRepository", args![GH2310_CONTAINER])?;
        let result = repository.call("find", args![document.get("id")?])?;

        assert_instance_of(GH2310_CONTAINER, &result);
        assert_same(document.get("id")?, result.get("id")?);
        assert_null(result.get("embedded")?);
        Ok(())
    });
}

#[test]
fn testAggregatorBuilderWithNullableEmbeddedAfterInsert() {
    run(
        &TEST,
        "testAggregatorBuilderWithNullableEmbeddedAfterInsert",
        |this| {
            let document = new(GH2310_CONTAINER, args![Value::Null, Value::Null])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            let agg_builder = this
                .dm()
                .call("createAggregationBuilder", args![GH2310_CONTAINER])?;
            agg_builder
                .call("match", &[])?
                .call("field", args!["id"])?
                .call("equals", args![document.get("id")?])?;
            let result = agg_builder
                .call("hydrate", args![GH2310_CONTAINER])?
                .call("getAggregation", &[])?
                .call("getIterator", &[])?
                .call("current", &[])?;

            assert_instance_of(GH2310_CONTAINER, &result);
            assert_same(document.get("id")?, result.get("id")?);
            assert_null(result.get("embedded")?);
            Ok(())
        },
    );
}

#[test]
fn testFindWithNullableEmbeddedAfterUpdate() {
    run(&TEST, "testFindWithNullableEmbeddedAfterUpdate", |this| {
        let document = new(
            GH2310_CONTAINER,
            args![Value::Null, new(GH2310_EMBEDDED, &[])?],
        )?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;

        // Update embedded document to trigger nullable behaviour
        document.set("embedded", Value::Null)?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let repository = this.dm().call("getRepository", args![GH2310_CONTAINER])?;
        let result = repository.call("find", args![document.get("id")?])?;

        assert_instance_of(GH2310_CONTAINER, &result);
        assert_same(document.get("id")?, result.get("id")?);
        assert_null(result.get("embedded")?);
        Ok(())
    });
}

#[test]
fn testAggregatorBuilderWithNullableEmbeddedAfterUpdate() {
    run(
        &TEST,
        "testAggregatorBuilderWithNullableEmbeddedAfterUpdate",
        |this| {
            let document = new(
                GH2310_CONTAINER,
                args![Value::Null, new(GH2310_EMBEDDED, &[])?],
            )?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            // Update embedded document to trigger nullable behaviour
            document.set("embedded", Value::Null)?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let agg_builder = this
                .dm()
                .call("createAggregationBuilder", args![GH2310_CONTAINER])?;
            agg_builder
                .call("match", &[])?
                .call("field", args!["id"])?
                .call("equals", args![document.get("id")?])?;
            let result = agg_builder
                .call("hydrate", args![GH2310_CONTAINER])?
                .call("getAggregation", &[])?
                .call("getIterator", &[])?
                .call("current", &[])?;

            assert_instance_of(GH2310_CONTAINER, &result);
            assert_same(document.get("id")?, result.get("id")?);
            assert_null(result.get("embedded")?);
            Ok(())
        },
    );
}

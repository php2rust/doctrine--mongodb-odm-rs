//! Upstream: doctrine/mongodb-odm tests/Tests/Query/PipelineUpdateTest.php

use crate::php::{test_case as base, *};

const USER: &str = "Documents\\User";
const BAD_METHOD_CALL_EXCEPTION: &str = "BadMethodCallException";
const PIPELINE: &str = "MongoDB\\Builder\\Pipeline";
const STAGE: &str = "MongoDB\\Builder\\Stage";
const EXPRESSION: &str = "MongoDB\\Builder\\Expression";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Query\\PipelineUpdateTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("user1", new(USER, &[])?)?;
    this.get("user1")?.call("setUsername", args!["foo"])?;
    this.get("user1")?.call("setHits", args![1])?;

    this.set("user2", new(USER, &[])?)?;
    this.get("user2")?.call("setUsername", args!["bar"])?;
    this.get("user2")?.call("setHits", args![2])?;

    this.dm().call("persist", args![this.get("user1")?])?;
    this.dm().call("persist", args![this.get("user2")?])?;

    this.dm().call("flush", &[])?;
    Ok(Value::Null)
}

#[test]
fn testUpdateManyWithWrongType() {
    run(&TEST, "testUpdateManyWithWrongType", |this| {
        expect_exception(BAD_METHOD_CALL_EXCEPTION)
            .message("The pipeline() method can only be used with update or findAndUpdate queries.")
            .thrown_by(|| {
                this.dm()
                    .call("createQueryBuilder", args![USER])?
                    .call("pipeline", args![array![]])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testUpdateOneWithAggregationBuilder() {
    run(&TEST, "testUpdateOneWithAggregationBuilder", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;
        builder
            .call("set", &[])?
            .call("field", args!["hits"])?
            .call("add", args!["$hits", 1])?;

        this.dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateOne", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["foo"])?
            .call("pipeline", args![builder])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("clear", &[])?;

        let user1 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user1")?.call("getId", &[])?])?;
        assert_same(2, user1.call("getHits", &[])?);

        let user2 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user2")?.call("getId", &[])?])?;
        assert_same(2, user2.call("getHits", &[])?);
        Ok(())
    });
}

#[test]
fn testUpdateOneWithDriverPipeline() {
    run(&TEST, "testUpdateOneWithDriverPipeline", |this| {
        let pipeline = new(
            PIPELINE,
            args![call_static(
                STAGE,
                "set",
                args![
                    array! { "hits" => call_static(EXPRESSION, "add", args![call_static(EXPRESSION, "fieldPath", args!["hits"])?, 1])? }
                ]
            )?],
        )?;

        this.dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateOne", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["foo"])?
            .call("pipeline", args![pipeline])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("clear", &[])?;

        let user1 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user1")?.call("getId", &[])?])?;
        assert_same(2, user1.call("getHits", &[])?);

        let user2 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user2")?.call("getId", &[])?])?;
        assert_same(2, user2.call("getHits", &[])?);
        Ok(())
    });
}

#[test]
fn testUpdateOneWithPipelineArray() {
    run(&TEST, "testUpdateOneWithPipelineArray", |this| {
        this.dm().call("createQueryBuilder", args![USER])?.call("updateOne", &[])?.call("field", args!["username"])?.call("equals", args!["foo"])?.call("pipeline", args![array![array! { "$set" => array! { "hits" => array! { "$sum" => array!["$hits", 1] } } }]])?.call("getQuery", &[])?.call("execute", &[])?;

        this.dm().call("clear", &[])?;

        let user1 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user1")?.call("getId", &[])?])?;
        assert_same(2, user1.call("getHits", &[])?);

        let user2 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user2")?.call("getId", &[])?])?;
        assert_same(2, user2.call("getHits", &[])?);
        Ok(())
    });
}

#[test]
fn testUpdateManyWithAggregationBuilder() {
    run(&TEST, "testUpdateManyWithAggregationBuilder", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;
        builder
            .call("set", &[])?
            .call("field", args!["hits"])?
            .call("multiply", args!["$hits", 2])?;

        this.dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateMany", &[])?
            .call("pipeline", args![builder])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("clear", &[])?;

        let user1 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user1")?.call("getId", &[])?])?;
        assert_same(2, user1.call("getHits", &[])?);

        let user2 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user2")?.call("getId", &[])?])?;
        assert_same(4, user2.call("getHits", &[])?);
        Ok(())
    });
}

#[test]
fn testUpdateManyWithDriverPipeline() {
    run(&TEST, "testUpdateManyWithDriverPipeline", |this| {
        let pipeline = new(
            PIPELINE,
            args![call_static(
                STAGE,
                "set",
                args![
                    array! { "hits" => call_static(EXPRESSION, "multiply", args![call_static(EXPRESSION, "fieldPath", args!["hits"])?, 2])? }
                ]
            )?],
        )?;

        this.dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateMany", &[])?
            .call("pipeline", args![pipeline])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("clear", &[])?;

        let user1 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user1")?.call("getId", &[])?])?;
        assert_same(2, user1.call("getHits", &[])?);

        let user2 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user2")?.call("getId", &[])?])?;
        assert_same(4, user2.call("getHits", &[])?);
        Ok(())
    });
}

#[test]
fn testUpdateManyWithPipelineArray() {
    run(&TEST, "testUpdateManyWithPipelineArray", |this| {
        this.dm().call("createQueryBuilder", args![USER])?.call("updateMany", &[])?.call("pipeline", args![array![array! { "$set" => array! { "hits" => array! { "$multiply" => array!["$hits", 2] } } }]])?.call("getQuery", &[])?.call("execute", &[])?;

        this.dm().call("clear", &[])?;

        let user1 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user1")?.call("getId", &[])?])?;
        assert_same(2, user1.call("getHits", &[])?);

        let user2 = this
            .dm()
            .call("getRepository", args![USER])?
            .call("find", args![this.get("user2")?.call("getId", &[])?])?;
        assert_same(4, user2.call("getHits", &[])?);
        Ok(())
    });
}

#[test]
fn testFindOneAndUpdateWithAggregationBuilder() {
    run(
        &TEST,
        "testFindOneAndUpdateWithAggregationBuilder",
        |this| {
            let builder = this.dm().call("createAggregationBuilder", args![USER])?;
            builder
                .call("set", &[])?
                .call("field", args!["hits"])?
                .call("add", args!["$hits", 1])?;

            let user = this
                .dm()
                .call("createQueryBuilder", args![USER])?
                .call("findAndUpdate", &[])?
                .call("returnNew", &[])?
                .call("field", args!["username"])?
                .call("equals", args!["foo"])?
                .call("pipeline", args![builder])?
                .call("getQuery", &[])?
                .call("execute", &[])?;

            assert_instance_of(USER, &user);
            assert_same(2, user.call("getHits", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testFindOneAndUpdateWithDriverPipeline() {
    run(&TEST, "testFindOneAndUpdateWithDriverPipeline", |this| {
        base::markTestSkipped(
            this,
            args!["Collection::findAndUpdate does not support pipeline updates (PHPLIB-1699)"],
        )?;

        let pipeline = new(
            PIPELINE,
            args![call_static(
                STAGE,
                "set",
                args![
                    array! { "hits" => call_static(EXPRESSION, "add", args![call_static(EXPRESSION, "fieldPath", args!["hits"])?, 1])? }
                ]
            )?],
        )?;

        let user = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("findAndUpdate", &[])?
            .call("returnNew", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["foo"])?
            .call("pipeline", args![pipeline])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        assert_instance_of(USER, &user);
        assert_same(2, user.call("getHits", &[])?);
        Ok(())
    });
}

#[test]
fn testFindOneAndUpdateWithPipelineArray() {
    run(&TEST, "testFindOneAndUpdateWithPipelineArray", |this| {
        let user = this.dm().call("createQueryBuilder", args![USER])?.call("findAndUpdate", &[])?.call("returnNew", &[])?.call("field", args!["username"])?.call("equals", args!["foo"])?.call("pipeline", args![array![array! { "$set" => array! { "hits" => array! { "$sum" => array!["$hits", 1] } } }]])?.call("getQuery", &[])?.call("execute", &[])?;

        assert_instance_of(USER, &user);
        assert_same(2, user.call("getHits", &[])?);
        Ok(())
    });
}

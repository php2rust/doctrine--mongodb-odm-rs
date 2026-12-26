//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/MergeTest.php

use crate::php::*;

const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
const USER: &str = "Documents\\User";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\MergeTest",
    ..TestClass::BASE
};

#[test]
fn testStageWithClassName() {
    run(&TEST, "testStageWithClassName", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder
            .call("merge", &[])?
            .call("into", args![USER])?
            .call("on", args!["_id"])?
            .call("whenMatched", args!["keepExisting"])?;

        let expected_pipeline = array![
            array! { "$merge" => cast_object(array! { "into" => "users", "on" => "_id", "whenMatched" => "keepExisting" }) }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testStageWithCollectionName() {
    run(&TEST, "testStageWithCollectionName", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder
            .call("merge", &[])?
            .call("into", args!["someRandomCollectionName"])?
            .call("let", args![array! { "foo" => "bar" }])?
            .call("whenNotMatched", args!["discard"])?;

        let expected_pipeline = array![
            array! { "$merge" => cast_object(array! { "into" => "someRandomCollectionName", "let" => array! { "foo" => "bar" }, "whenNotMatched" => "discard" }) }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

fn providePipeline(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Array", array! { "pipeline" => array![array! { "$set" => array! { "foo" => "bar" } }, array! { "$unset" => array!["bar"] }] });

    yielded.pair("Builder", array! { "pipeline" => closure(|a| {
        let builder = param(a, 0);
        builder.call("set", &[])?.call("field", args!["foo"])?.call("expression", args!["bar"])?.call("unset", args!["bar"])?;


        Ok(builder.clone())
    }) });
    Ok(yielded.finish())
}

#[test]
fn testStageWithPipeline() {
    run_with(
        &TEST,
        "testStageWithPipeline",
        &[providePipeline],
        |this, a| {
            let mut pipeline = param(a, 0);
            if is_callable(args![pipeline])?.is_truthy() {
                pipeline = pipeline.invoke(args![
                    this.dm()
                        .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?
                ])?;
            }

            let builder = this
                .dm()
                .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
            builder
                .call("merge", &[])?
                .call("into", args!["someRandomCollectionName"])?
                .call("whenMatched", args![pipeline])?;

            let expected_pipeline = array![
                array! { "$merge" => cast_object(array! { "into" => "someRandomCollectionName", "whenMatched" => array![array! { "$set" => array! { "foo" => "bar" } }, array! { "$unset" => array!["bar"] }] }) }
            ];

            assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testStageWithReusedPipeline() {
    run(&TEST, "testStageWithReusedPipeline", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        let set_stage = builder
            .call("set", &[])?
            .call("field", args!["foo"])?
            .call("expression", args!["bar"])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION)
            .message("Cannot use the same Builder instance for $merge whenMatched pipeline.")
            .thrown_by(|| {
                builder
                    .call("merge", &[])?
                    .call("into", args!["someRandomCollectionName"])?
                    .call("whenMatched", args![set_stage])?;
                Ok(())
            })?;
        Ok(())
    });
}

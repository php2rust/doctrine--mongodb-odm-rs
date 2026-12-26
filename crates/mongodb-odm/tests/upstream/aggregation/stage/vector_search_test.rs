//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/VectorSearchTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const VECTOR_EMBEDDING: &str = "Documents\\VectorEmbedding";
const VECTOR_TYPE: &str = "MongoDB\\BSON\\VectorType";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const BINARY_TYPE_GENERIC: i64 = 0;
const USER: &str = "Documents\\User";
const VECTOR_SEARCH: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\VectorSearch";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\VectorSearchTest",
    ..TestClass::BASE
};

#[test]
fn testEmptyStage() {
    run(&TEST, "testEmptyStage", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        assert_same(
            array! { "$vectorSearch" => array![] },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testExact() {
    run(&TEST, "testExact", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("exact", args![true])?;
        assert_same(
            array! { "$vectorSearch" => array! { "exact" => true } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFilterArray() {
    run(&TEST, "testFilterArray", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call(
            "filter",
            args![array! { "status" => array! { "$ne" => "inactive" } }],
        )?;
        assert_same(
            array! { "$vectorSearch" => array! { "filter" => array! { "status" => array! { "$ne" => "inactive" } } } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFilterExpr() {
    run(&TEST, "testFilterExpr", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        let builder = list.at(1)?;
        stage.call(
            "filter",
            args![
                builder
                    .call("matchExpr", &[])?
                    .call("field", args!["status"])?
                    .call("notEqual", args!["inactive"])?
            ],
        )?;
        assert_same(
            array! { "$vectorSearch" => array! { "filter" => array! { "status" => array! { "$ne" => "inactive" } } } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testIndex() {
    run(&TEST, "testIndex", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("index", args!["myIndex"])?;
        assert_same(
            array! { "$vectorSearch" => array! { "index" => "myIndex" } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testLimit() {
    run(&TEST, "testLimit", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("limit", args![10])?;
        assert_same(
            array! { "$vectorSearch" => array! { "limit" => 10 } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testNumCandidates() {
    run(&TEST, "testNumCandidates", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("numCandidates", args![5])?;
        assert_same(
            array! { "$vectorSearch" => array! { "numCandidates" => 5 } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testModel() {
    run(&TEST, "testModel", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("model", args!["voyage-4"])?;
        assert_same(
            array! { "$vectorSearch" => array! { "model" => "voyage-4" } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testPath() {
    run(&TEST, "testPath", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("path", args!["vectorField"])?;
        assert_same(
            array! { "$vectorSearch" => array! { "path" => "vectorField" } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testQuery() {
    run(&TEST, "testQuery", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("query", args!["semantic search text"])?;
        assert_same(
            array! { "$vectorSearch" => array! { "query" => "semantic search text" } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testPathIsPrepared() {
    run(&TEST, "testPathIsPrepared", |this| {
        let list = createVectorSearchStage(this, args![VECTOR_EMBEDDING])?;
        let stage = list.at(0)?;
        stage.call("path", args!["vectorFloat"])?;
        assert_same(
            array! { "$vectorSearch" => array! { "path" => "db_vector_float" } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testQueryVector() {
    run(&TEST, "testQueryVector", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("queryVector", args![array![1, 2, 3]])?;
        assert_same(
            array! { "$vectorSearch" => array! { "queryVector" => array![1, 2, 3] } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testQueryVectorAcceptsBinary() {
    run(&TEST, "testQueryVectorAcceptsBinary", |this| {
        let mut binary_vector = Value::Null;
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        if enum_exists(args![VECTOR_TYPE])?.is_truthy() {
            binary_vector = call_static(
                BINARY,
                "fromVector",
                args![array![1, 2, 3], enum_case(VECTOR_TYPE, "Int8")],
            )?;
            assert_instance_of(BINARY, &binary_vector);
        } else {
            binary_vector = new(BINARY, args![b"\x03\x00\x01\x02\x03".to_vec(), 9])?;
        }

        stage.call("queryVector", args![binary_vector])?;
        assert_same(
            array! { "$vectorSearch" => array! { "queryVector" => binary_vector } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testQueryVectorInvalidType() {
    run_with(
        &TEST,
        "testQueryVectorInvalidType",
        &[|_, _| {
            Ok(array![
                array![
                    new(
                        BINARY,
                        args![b"\x03\x00\x01\x02\x03".to_vec(), BINARY_TYPE_GENERIC]
                    )?,
                    "Binary query vector must be of type 9 (Vector), got 0."
                ],
                array![
                    array! { 1 => 1, 2 => 3 },
                    "Query vector must be a list of numbers, got an associative array."
                ],
                array![array![], "Query vector cannot be an empty array."]
            ])
        }],
        |this, a| {
            let query_vector = param(a, 0);
            let message = param(a, 1);
            let list = createVectorSearchStage(this, &[])?;
            let stage = list.at(0)?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION)
                .message(&message)
                .thrown_by(|| {
                    stage.call("queryVector", args![query_vector])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testQueryAfterQueryVectorThrows() {
    run(&TEST, "testQueryAfterQueryVectorThrows", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("queryVector", args![array![1, 2, 3]])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION)
            .message("Cannot use both query() and queryVector()")
            .thrown_by(|| {
                stage.call("query", args!["search text"])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testQueryVectorAfterQueryThrows() {
    run(&TEST, "testQueryVectorAfterQueryThrows", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("query", args!["search text"])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION)
            .message("Cannot use both query() and queryVector()")
            .thrown_by(|| {
                stage.call("queryVector", args![array![1, 2, 3]])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testNumCandidatesAfterExactThrows() {
    run(&TEST, "testNumCandidatesAfterExactThrows", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("exact", args![true])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION)
            .message("Cannot use numCandidates() with exact(true)")
            .thrown_by(|| {
                stage.call("numCandidates", args![10])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testExactAfterNumCandidatesThrows() {
    run(&TEST, "testExactAfterNumCandidatesThrows", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage.call("numCandidates", args![10])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION)
            .message("Cannot use numCandidates() with exact(true)")
            .thrown_by(|| {
                stage.call("exact", args![true])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testChainingAllOptions() {
    run(&TEST, "testChainingAllOptions", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        let builder = list.at(1)?;
        stage
            .call("exact", args![false])?
            .call(
                "filter",
                args![
                    builder
                        .call("matchExpr", &[])?
                        .call("field", args!["status"])?
                        .call("notEqual", args!["inactive"])?
                ],
            )?
            .call("index", args!["idx"])?
            .call("limit", args![7])?
            .call("numCandidates", args![3])?
            .call("path", args!["vec"])?
            .call("queryVector", args![array![0.1, 0.2]])?;
        assert_same(
            array! { "$vectorSearch" => array! { "exact" => false, "filter" => array! { "status" => array! { "$ne" => "inactive" } }, "index" => "idx", "limit" => 7, "numCandidates" => 3, "path" => "vec", "queryVector" => array![0.1, 0.2] } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testChainingAutoEmbedOptions() {
    run(&TEST, "testChainingAutoEmbedOptions", |this| {
        let list = createVectorSearchStage(this, &[])?;
        let stage = list.at(0)?;
        stage
            .call("index", args!["idx"])?
            .call("path", args!["vec"])?
            .call("query", args!["semantic search text"])?
            .call("model", args!["voyage-4"])?;
        assert_same(
            array! { "$vectorSearch" => array! { "index" => "idx", "model" => "voyage-4", "path" => "vec", "query" => "semantic search text" } },
            stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

fn createVectorSearchStage(this: &Case, a: &[Value]) -> R {
    let class_name = param_or(a, 0, USER);
    let mut builder = Value::Null;
    Ok(array![
        new(
            VECTOR_SEARCH,
            args![
                {
                    builder =
                        aggregation_test_trait::getTestAggregationBuilder(this, args![class_name])?;
                    builder.clone()
                },
                this.dm()
                    .call("getUnitOfWork", &[])?
                    .call("getDocumentPersister", args![class_name])?
            ]
        )?,
        builder
    ])
}

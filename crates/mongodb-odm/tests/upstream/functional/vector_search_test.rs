//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/VectorSearchTest.php

use crate::php::{test_case as base, *};

const VECTOR_EMBEDDING: &str = "Documents\\VectorEmbedding";
const WRITE_CONCERN: &str = "MongoDB\\Driver\\WriteConcern";
const WRITE_CONCERN_MAJORITY: &str = "majority";
const AUTO_EMBEDDING_ARTICLE: &str = "Documents\\AutoEmbeddingArticle";
const COMMAND_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\CommandException";
const TYPE_VECTOR_FLOAT32: &str = "vector_float32";
const TYPE_VECTOR_INT8: &str = "vector_int8";
const BINARY: &str = "MongoDB\\BSON\\Binary";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\VectorSearchTest",
    ..TestClass::BASE
};

pub fn testAtlasVectorSearch_value(this: &Case, _: &[Value]) -> R {
    let mut builder = Value::Null;

    // Create the collection by ensuring the schema
    let schema_manager = this.dm().call("getSchemaManager", &[])?;

    // Create the collection and vector search indexes
    schema_manager.call("createDocumentCollection", args![VECTOR_EMBEDDING])?;

    // Insert some test documents with vector embeddings
    let doc1 = new(VECTOR_EMBEDDING, &[])?;
    doc1.set("vectorFloat", array![1.0, 2.0, 3.0])?;
    doc1.set("vectorInt", array![1, 2, 3])?;
    doc1.set("filterField", "active")?;

    let doc2 = new(VECTOR_EMBEDDING, &[])?;
    doc2.set("vectorFloat", array![4.0, 5.0, 6.0])?;
    doc2.set("vectorInt", array![4, 5, 6])?;
    doc2.set("filterField", "inactive")?;

    let doc3 = new(VECTOR_EMBEDDING, &[])?;
    doc3.set("vectorFloat", array![1.5, 2.5, 3.5])?;
    doc3.set("vectorInt", array![2, 3, 4])?;
    doc3.set("filterField", "active")?;

    this.dm().call("persist", args![doc1])?;
    this.dm().call("persist", args![doc2])?;
    this.dm().call("persist", args![doc3])?;

    // Write with majority concern to ensure data is visible for search
    this.dm().call(
        "flush",
        args![array! { "writeConcern" => new(WRITE_CONCERN, args![WRITE_CONCERN_MAJORITY])? }],
    )?;

    // Index must be created after data insertion, so the index status is not immediately "READY"
    schema_manager.call("createDocumentSearchIndexes", args![VECTOR_EMBEDDING])?;

    // Wait for the search index to be ready (Atlas Local needs time to build the index)
    schema_manager.call("waitForSearchIndexes", args![array![VECTOR_EMBEDDING]])?;

    let mut results = this
        .dm()
        .call("createQueryBuilder", args![VECTOR_EMBEDDING])?
        .call("getQuery", &[])?
        .call("toArray", &[])?;
    assert_count(3, &results);

    for (_, result) in results.each()? {
        assert_instance_of(VECTOR_EMBEDDING, &result);

        assert_is_array(result.get("vectorFloat")?);
        assert_count(3, result.get("vectorFloat")?);
        assert_is_array(result.get("vectorInt")?);
        assert_count(3, result.get("vectorInt")?);
    }

    results = this
        .dm()
        .call("createAggregationBuilder", args![VECTOR_EMBEDDING])?
        .call("vectorSearch", &[])?
        .call("index", args!["default"])?
        .call("queryVector", args![array![1.1, 2.1, 3.1]])?
        .call("path", args!["vectorFloat"])?
        .call("numCandidates", args![10])?
        .call("limit", args![5])?
        .call("set", &[])?
        .call("field", args!["score"])?
        .call(
            "expression",
            args![array! { "$meta" => "vectorSearchScore" }],
        )?
        .call("getAggregation", &[])?
        .call("execute", &[])?
        .call("toArray", &[])?;

    assert_count(3, &results);
    for (_, result) in results.each()? {
        assert_is_array(&result);
        assert_is_float(result.at("score")?);
    }

    // Test with filter
    results = ({
        builder = this
            .dm()
            .call("createAggregationBuilder", args![VECTOR_EMBEDDING])?;
        builder.clone()
    })
    .call("hydrate", args![VECTOR_EMBEDDING])?
    .call("vectorSearch", &[])?
    .call("index", args!["vector_int"])?
    .call("queryVector", args![array![1, 1, 3]])?
    .call("path", args!["vectorInt"])?
    .call("numCandidates", args![10])?
    .call("limit", args![5])?
    .call(
        "filter",
        args![
            builder
                .call("matchExpr", &[])?
                .call("field", args!["filterField"])?
                .call("equals", args!["active"])?
        ],
    )?
    .call("getAggregation", &[])?
    .call("execute", &[])?
    .call("toArray", &[])?;

    assert_count(2, &results);
    for (_, result) in results.each()? {
        assert_instance_of(VECTOR_EMBEDDING, &result);
        assert_equals("active", result.get("filterField")?);
    }
    Ok(Value::Null)
}

#[test]
fn testAtlasVectorSearch() {
    run(&TEST, "testAtlasVectorSearch", |this| {
        testAtlasVectorSearch_value(this, &[])?;
        Ok(())
    });
}

#[test]
fn testAtlasAutoEmbedding() {
    run(&TEST, "testAtlasAutoEmbedding", |this| {
        let schema_manager = this.dm().call("getSchemaManager", &[])?;
        schema_manager.call("createDocumentCollection", args![AUTO_EMBEDDING_ARTICLE])?;

        let doc1 = new(AUTO_EMBEDDING_ARTICLE, &[])?;
        doc1.set("content", "MongoDB is a document-oriented NoSQL database")?;
        doc1.set("category", "database")?;

        let doc2 = new(AUTO_EMBEDDING_ARTICLE, &[])?;
        doc2.set(
            "content",
            "Atlas Vector Search enables semantic similarity queries on MongoDB",
        )?;
        doc2.set("category", "database")?;

        // Non-matching documents — unrelated topics
        let doc3 = new(AUTO_EMBEDDING_ARTICLE, &[])?;
        doc3.set("content", "How to make a perfect chocolate cake at home")?;
        doc3.set("category", "cooking")?;

        let doc4 = new(AUTO_EMBEDDING_ARTICLE, &[])?;
        doc4.set("content", "Top 10 hiking trails in the Swiss Alps")?;
        doc4.set("category", "travel")?;

        let doc5 = new(AUTO_EMBEDDING_ARTICLE, &[])?;
        doc5.set(
            "content",
            "The history of the Olympic Games from ancient Greece to today",
        )?;
        doc5.set("category", "sports")?;

        this.dm().call("persist", args![doc1])?;
        this.dm().call("persist", args![doc2])?;
        this.dm().call("persist", args![doc3])?;
        this.dm().call("persist", args![doc4])?;
        this.dm().call("persist", args![doc5])?;
        this.dm().call(
            "flush",
            args![array! { "writeConcern" => new(WRITE_CONCERN, args![WRITE_CONCERN_MAJORITY])? }],
        )?;

        let result = (|| -> R<()> {
            schema_manager.call("createDocumentSearchIndexes", args![AUTO_EMBEDDING_ARTICLE])?;
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, COMMAND_EXCEPTION) => {
                let e = exception(&thrown);
                if str_contains(args![e.call("getMessage", &[])?, "not registered"])?.is_truthy() {
                    base::markTestSkipped(
                        this,
                        args![
                            "Autoembedding requires an Atlas cluster with a registered embedding model. Set VOYAGE_API_KEY"
                        ],
                    )?;
                }

                return throw(&e);
            }
            Err(thrown) => return Err(thrown),
        }

        schema_manager.call(
            "waitForSearchIndexes",
            args![array![AUTO_EMBEDDING_ARTICLE], 120_000],
        )?;

        // Query with a lighter model (voyage-4-lite) than the indexing model (voyage-4-large); all voyage-4 embeddings are compatible
        let results = this
            .dm()
            .call("createAggregationBuilder", args![AUTO_EMBEDDING_ARTICLE])?
            .call("hydrate", args![AUTO_EMBEDDING_ARTICLE])?
            .call("vectorSearch", &[])?
            .call("index", args!["default"])?
            .call("path", args!["content"])?
            .call("query", args!["NoSQL document database"])?
            .call("model", args!["voyage-4-lite"])?
            .call("numCandidates", args![10])?
            .call("limit", args![2])?
            .call("getAggregation", &[])?
            .call("execute", &[])?
            .call("toArray", &[])?;

        assert_count(2, &results);
        for (_, result) in results.each()? {
            assert_instance_of(AUTO_EMBEDDING_ARTICLE, &result);
            assert_same("database", result.get("category")?);
        }
        Ok(())
    });
}

#[test]
fn testAtlasVectorSearchWithBinaryType() {
    run(&TEST, "testAtlasVectorSearchWithBinaryType", |this| {
        let mut cm = this
            .dm()
            .call("getClassMetadata", args![VECTOR_EMBEDDING])?;

        cm.write(
            &[
                property_step("fieldMappings"),
                at("vectorFloat"),
                at("type"),
            ],
            TYPE_VECTOR_FLOAT32,
        )?;
        cm.write(
            &[property_step("fieldMappings"), at("vectorInt"), at("type")],
            TYPE_VECTOR_INT8,
        )?;

        // Change the collection name to avoid conflicts with asynchronous index building
        cm.set(
            "collection",
            concat(args![cm.get("collection")?, "_binary_type"]),
        )?;

        testAtlasVectorSearch_value(this, &[])?;

        // Ensure that the vectors are stored in as binary vectors
        let doc = this
            .dm()
            .call("getDocumentCollection", args![VECTOR_EMBEDDING])?
            .call("findOne", args![array! { "filterField" => "active" }])?;
        assert_is_array(&doc);
        assert_instance_of(BINARY, doc.at("vectorInt")?);
        assert_instance_of(BINARY, doc.at("db_vector_float")?);
        Ok(())
    });
}

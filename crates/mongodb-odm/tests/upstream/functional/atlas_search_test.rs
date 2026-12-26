//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/AtlasSearchTest.php

use crate::php::*;

const CMS_ARTICLE: &str = "Documents\\CmsArticle";
const CMS_USER: &str = "Documents\\CmsUser";
const WRITE_CONCERN: &str = "MongoDB\\Driver\\WriteConcern";
const WRITE_CONCERN_MAJORITY: &str = "majority";
const SCHEMA_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\SchemaException";
const ANONYMOUS156: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AtlasSearchTest\\Anonymous156";
const STAGE: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage";

/// The classes of the file.
pub fn declare() {
    class(ANONYMOUS156).extends(STAGE)
        .method("getExpression", |_, _| {
        Ok(array! { "$search" => array! { "text" => array! { "query" => "Atlas Search", "path" => "text" } } })
    })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AtlasSearchTest",
    ..TestClass::BASE
};

#[test]
fn testAtlasSearch() {
    run(&TEST, "testAtlasSearch", |this| {
        let schema_manager = this.dm().call("getSchemaManager", &[])?;
        schema_manager.call("createDocumentCollection", args![CMS_ARTICLE])?;

        let user = new(CMS_USER, &[])?;
        user.set("status", "active")?;
        this.dm().call("persist", args![user])?;

        let article1 = new(CMS_ARTICLE, &[])?;
        article1.set("topic", "Technology")?;
        article1.set("title", "Introduction to MongoDB Atlas Search")?;
        article1.set("text", "MongoDB Atlas Search provides full-text search capabilities with advanced features like autocomplete and fuzzy matching.")?;
        article1.call("setAuthor", args![user])?;

        let article2 = new(CMS_ARTICLE, &[])?;
        article2.set("topic", "Database")?;
        article2.set("title", "Working with Document Databases")?;
        article2.set("text", "Document databases like MongoDB offer flexible schema design and powerful query capabilities for modern applications.")?;
        article2.call("setAuthor", args![user])?;

        let article3 = new(CMS_ARTICLE, &[])?;
        article3.set("topic", "Programming")?;
        article3.set("title", "PHP and MongoDB Integration")?;
        article3.set("text", "The MongoDB ODM for PHP provides an easy way to work with MongoDB documents using object-oriented programming.")?;
        article3.call("setAuthor", args![user])?;

        this.dm().call("persist", args![article1])?;
        this.dm().call("persist", args![article2])?;
        this.dm().call("persist", args![article3])?;

        // Write with majority concern to ensure data is visible for search
        this.dm().call(
            "flush",
            args![array! { "writeConcern" => new(WRITE_CONCERN, args![WRITE_CONCERN_MAJORITY])? }],
        )?;

        // Index must be created after data insertion, so the index status is not immediately "READY"
        schema_manager.call("createDocumentSearchIndexes", args![CMS_ARTICLE])?;

        // Wait for the search index to be ready (Atlas Local needs time to build the index)
        schema_manager.call("waitForSearchIndexes", args![array![CMS_ARTICLE, CMS_USER]])?;

        let mut results = this
            .dm()
            .call("createAggregationBuilder", args![CMS_ARTICLE])?
            .call("search", &[])?
            .call("index", args!["search_articles"])?
            .call("autocomplete", &[])?
            .call("query", args!["Mongo"])?
            .call("path", args!["title"])?
            .call("fuzzy", args![2, 2])?
            .call("limit", args![5])?
            .call("getAggregation", &[])?
            .call("execute", &[])?
            .call("toArray", &[])?;

        assert_not_empty(&results);

        results = this
            .dm()
            .call("createAggregationBuilder", args![CMS_ARTICLE])?
            .call("search", &[])?
            .call("index", args!["search_articles"])?
            .call("compound", &[])?
            .call("must", &[])?
            .call("text", &[])?
            .call("query", args!["database"])?
            .call("path", args!["text"])?
            .call("should", &[])?
            .call("text", &[])?
            .call("query", args!["MongoDB"])?
            .call("path", args!["title"])?
            .call("addFields", &[])?
            .call("field", args!["score"])?
            .call("expression", args![array! { "$meta" => "searchScore" }])?
            .call("sort", args![array! { "score" => "searchScore" }])?
            .call("getAggregation", &[])?
            .call("execute", &[])?
            .call("toArray", &[])?;

        for (_, result) in results.each()? {
            assert_is_array(&result);
            assert_string_contains_string_ignoring_case("database", result.at("text")?);
        }

        results = this
            .dm()
            .call("createAggregationBuilder", args![CMS_ARTICLE])?
            .call("search", &[])?
            .call("index", args!["search_articles"])?
            .call("text", &[])?
            .call("query", args!["Atlas Search"])?
            .call("path", args!["text"])?
            .call("highlight", args!["text", 100, 1])?
            .call("addFields", &[])?
            .call("field", args!["highlights"])?
            .call(
                "expression",
                args![array! { "$meta" => "searchHighlights" }],
            )?
            .call("getAggregation", &[])?
            .call("execute", &[])?
            .call("toArray", &[])?;

        for (_, result) in results.each()? {
            assert_is_array(&result);
            assert_is_array(result.at("highlights")?);
        }

        results = this
            .dm()
            .call("createAggregationBuilder", args![CMS_ARTICLE])?
            .call("search", &[])?
            .call("index", args!["search_articles"])?
            .call("text", &[])?
            .call("query", args!["MongoDB"])?
            .call("path", args!["title", "text"])?
            .call("countDocuments", args!["total"])?
            .call("getAggregation", &[])?
            .call("execute", &[])?
            .call("toArray", &[])?;

        assert_not_empty(&results);
        Ok(())
    });
}

#[test]
fn testIndexNotCreated() {
    run(&TEST, "testIndexNotCreated", |this| {
        let aggregation = this
            .dm()
            .call("createAggregationBuilder", args![CMS_ARTICLE])?
            .call("search", &[])?
            .call("index", args!["search_articles"])?
            .call("text", &[])?
            .call("query", args!["Atlas Search"])?
            .call("path", args!["text"])?
            .call("getAggregation", &[])?;
        expect_exception(SCHEMA_EXCEPTION).message_matches(r#"#^The search index "search_articles" of the collection "[^."]+\.CmsArticle" is not found\.$#"#).thrown_by(|| {
aggregation.call("execute", &[])?;
Ok(())
})?;
        Ok(())
    });
}

#[test]
fn testIndexNotCreatedWithoutException() {
    run(&TEST, "testIndexNotCreatedWithoutException", |this| {
        this.dm()
            .call("getConfiguration", &[])?
            .call("setAssertSearchIndexExistsForEmptyResult", args![false])?;

        let results = this
            .dm()
            .call("createAggregationBuilder", args![CMS_ARTICLE])?
            .call("search", &[])?
            .call("index", args!["search_articles"])?
            .call("text", &[])?
            .call("query", args!["Atlas Search"])?
            .call("path", args!["text"])?
            .call("getAggregation", &[])?
            .call("execute", &[])?;

        assert_count(0, results.call("toArray", &[])?);
        Ok(())
    });
}

#[test]
fn testIndexNotCreatedWithCustomStage() {
    run(&TEST, "testIndexNotCreatedWithCustomStage", |this| {
        let mut builder = Value::Null;
        let aggregation = ({
            builder = this
                .dm()
                .call("createAggregationBuilder", args![CMS_ARTICLE])?;
            builder.clone()
        })
        .call("addStage", args![new(ANONYMOUS156, args![builder])?])?
        .call("getAggregation", &[])?;
        expect_exception(SCHEMA_EXCEPTION).message_matches(r#"#^The search index "default" of the collection "[^."]+\.CmsArticle" is not found\.$#"#).thrown_by(|| {
aggregation.call("execute", &[])?;
Ok(())
})?;
        Ok(())
    });
}

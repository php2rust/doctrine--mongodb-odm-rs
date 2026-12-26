//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/SchemaManagerWaitForSearchIndexesTest.php

use crate::php::{test_case as base, *};

const CMS_ARTICLE: &str = "Documents\\CmsArticle";
const BULK_WRITE: &str = "MongoDB\\Driver\\BulkWrite";
const WRITE_CONCERN: &str = "MongoDB\\Driver\\WriteConcern";
const WRITE_CONCERN_MAJORITY: &str = "majority";
const SCHEMA_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\SchemaException";
const MONGO_DB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
const CMS_ADDRESS: &str = "Documents\\CmsAddress";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SchemaManagerWaitForSearchIndexesTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    // Randomize the collection name to avoid collisions when search indexes
    // are created or dropped asynchronously
    this.dm()
        .call("getClassMetadata", args![CMS_ARTICLE])?
        .call(
            "setCollection",
            args![format!(
                "articles_{}",
                text(&bin2hex(args![random_bytes(args![4])?])?)
            )],
        )?;
    Ok(Value::Null)
}

#[test]
fn testWait() {
    run_with(
        &TEST,
        "testWait",
        &[|_, _| Ok(array![array![0], array![50_000]])],
        |this, a| {
            let nb_documents = param(a, 0);
            let mut i = Value::Null;
            let schema_manager = this.dm().call("getSchemaManager", &[])?;
            let collection = this
                .dm()
                .call("getDocumentCollection", args![CMS_ARTICLE])?;

            schema_manager.call("createDocumentCollection", args![CMS_ARTICLE])?;

            if nb_documents.is_truthy() {
                let bulk = new(BULK_WRITE, &[])?;
                {
                    i = 0.to_value();
                    while ops::compare(&i.clone(), &nb_documents.clone()).is_lt() {
                        bulk.call("insert", args![array! { "topic" => format!("topic {}", text(&i)), "title" => format!("title {}", text(&i)), "text" => format!("text {}", text(&i)) }])?;
                        i = ops::add(&i.clone(), &Value::Int(1))?;
                    }
                }

                collection.call("getManager", &[])?.call("executeBulkWrite", args![collection.call("getNamespace", &[])?, bulk, array! { "writeConcern" => new(WRITE_CONCERN, args![WRITE_CONCERN_MAJORITY])? }])?;
            }

            // The index must be created after data insertion, so the index status is not immediately "READY"
            schema_manager.call("createDocumentSearchIndexes", args![CMS_ARTICLE])?;

            assert_not_same(
                "READY",
                collection
                    .call(
                        "listSearchIndexes",
                        args![array! { "name" => "search_articles" }],
                    )?
                    .call("current", &[])?
                    .at("status")?,
            );

            let start = hrtime(args![true])?;
            schema_manager.call("waitForSearchIndexes", args![array![CMS_ARTICLE]])?;
            let time_ms = ops::div(
                &ops::sub(&hrtime(args![true])?, &start.clone())?,
                &1_000_000.to_value(),
            )?;

            assert_same(&nb_documents, collection.call("aggregate", args![array![array! { "$searchMeta" => array! { "index" => "search_articles", "exists" => array! { "path" => "_id" }, "count" => array! { "type" => "total" } } }]])?.call("toArray", &[])?.at(0)?.at("count")?.at("total")?);

            assert_same(
                "READY",
                collection
                    .call(
                        "listSearchIndexes",
                        args![array! { "name" => "search_articles" }],
                    )?
                    .call("current", &[])?
                    .at("status")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testErrors() {
    run(&TEST, "testErrors", |this| {
        let schema_manager = this.dm().call("getSchemaManager", &[])?;

        // Search index missing
        let result = (|| -> R<()> {
            schema_manager.call("waitForSearchIndexes", args![array![CMS_ARTICLE]])?;
            fail("Expected SchemaException not thrown");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, SCHEMA_EXCEPTION) => {
                let exception_value = exception(&thrown);
                assert_same(
                    r#"The document class "Documents\CmsArticle" is missing the following search index(es): "search_articles""#,
                    exception_value.call("getMessage", &[])?,
                );
            }
            Err(thrown) => return Err(thrown),
        }

        schema_manager.call("createDocumentCollection", args![CMS_ARTICLE])?;
        schema_manager.call("createDocumentSearchIndexes", args![CMS_ARTICLE])?;

        // Timeout too short
        let result = (|| -> R<()> {
            schema_manager.call("waitForSearchIndexes", args![array![CMS_ARTICLE], 1])?;
            fail("Expected SchemaException not thrown");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, MONGO_DB_EXCEPTION) => {
                let exception_value = exception(&thrown);
                assert_same(
                    "Timed out waiting for search indexes to become queryable after 1 ms. Search indexes are not ready for the following class(es): Documents\\CmsArticle",
                    exception_value.call("getMessage", &[])?,
                );
            }
            Err(thrown) => return Err(thrown),
        }

        // Not specifying classes waits for all
        let result = (|| -> R<()> {
            schema_manager.call(
                "waitForSearchIndexes",
                args![array![CMS_ARTICLE, CMS_ADDRESS]],
            )?;
            fail("Expected SchemaException not thrown");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, SCHEMA_EXCEPTION) => {
                let exception_value = exception(&thrown);

                // The missing class varies depending on the test execution order,
                // classes are added to the ClassMetadataFactory in the order they are used
                assert_matches_regular_expression(
                    "#The document class \"Documents\\\\(CmsAddress|VectorEmbedding)\" is missing the following search index\\(es\\): \"default\"#",
                    exception_value.call("getMessage", &[])?,
                );
            }
            Err(thrown) => return Err(thrown),
        }

        // Remove the collection
        schema_manager.call("dropDocumentCollection", args![CMS_ARTICLE])?;

        let result = (|| -> R<()> {
            schema_manager.call("waitForSearchIndexes", args![array![CMS_ARTICLE]])?;
            fail("Expected SchemaException not thrown");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, SCHEMA_EXCEPTION) => {
                let exception_value = exception(&thrown);
                assert_same(
                    r#"The document class "Documents\CmsArticle" is missing the following search index(es): "search_articles""#,
                    exception_value.call("getMessage", &[])?,
                );
            }
            Err(thrown) => return Err(thrown),
        }
        Ok(())
    });
}

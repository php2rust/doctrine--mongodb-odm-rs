//! Upstream: doctrine/mongodb-odm tests/Tests/Persisters/PersistenceBuilderTest.php

use crate::php::{test_case as base, *};

const SAME_COLLECTION1: &str = "Documents\\Functional\\SameCollection1";
const SAME_COLLECTION2: &str = "Documents\\Functional\\SameCollection2";
const ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\Iterator";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";
const CMS_COMMENT: &str = "Documents\\CmsComment";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const CONFIGURABLE_PRODUCT: &str = "Documents\\Ecommerce\\ConfigurableProduct";
const CURRENCY: &str = "Documents\\Ecommerce\\Currency";
const ORDER: &str = "Documents\\Ecommerce\\Order";
const BASKET: &str = "Documents\\Ecommerce\\Basket";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Persisters\\PersistenceBuilderTest",
    set_up: setUp,
    tear_down: tearDown,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set(
        "pb",
        this.dm()
            .call("getUnitOfWork", &[])?
            .call("getPersistenceBuilder", &[])?,
    )?;
    Ok(Value::Null)
}

fn tearDown(this: &Case, _: &[Value]) -> R {
    this.unset(&[property_step("pb")])?;

    base::tearDown(this, &[])?;
    Ok(Value::Null)
}

#[test]
fn testQueryBuilderUpdateWithDiscriminatorMap() {
    run(
        &TEST,
        "testQueryBuilderUpdateWithDiscriminatorMap",
        |this| {
            let test_collection = new(SAME_COLLECTION1, &[])?;
            let id = "4f28aa84acee413889000001".to_value();

            test_collection.set("id", &id)?;
            test_collection.set("name", "First entry")?;
            this.dm().call("persist", args![test_collection])?;
            this.dm().call("flush", &[])?;
            this.uow().call("computeChangeSets", &[])?;

            let qb = this
                .dm()
                .call("createQueryBuilder", args![SAME_COLLECTION1])?;
            qb.call("updateOne", &[])?
                .call("field", args!["ok"])?
                .call("set", args![true])?
                .call("field", args!["test"])?
                .call("set", args!["OK! TEST"])?
                .call("field", args!["id"])?
                .call("equals", args![id])?;

            let query = qb.call("getQuery", &[])?;
            query.call("execute", &[])?;

            this.dm().call("refresh", args![test_collection])?;

            assert_equals("OK! TEST", test_collection.get("test")?);
            Ok(())
        },
    );
}

#[test]
fn testFindWithOrOnCollectionWithDiscriminatorMap() {
    run(
        &TEST,
        "testFindWithOrOnCollectionWithDiscriminatorMap",
        |this| {
            let same_collection1 = new(SAME_COLLECTION1, &[])?;
            let same_collection2a = new(SAME_COLLECTION2, &[])?;
            let same_collection2b = new(SAME_COLLECTION2, &[])?;
            let ids = array![
                "4f28aa84acee413889000001",
                "4f28aa84acee41388900002a",
                "4f28aa84acee41388900002b"
            ];

            same_collection1.set("id", ids.at(0)?)?;
            same_collection1.set("name", "First entry in SameCollection1")?;
            same_collection1.set("test", "test")?;
            this.dm().call("persist", args![same_collection1])?;
            this.dm().call("flush", &[])?;

            same_collection2a.set("id", ids.at(1)?)?;
            same_collection2a.set("name", "First entry in SameCollection2")?;
            same_collection2a.set("ok", true)?;
            this.dm().call("persist", args![same_collection2a])?;
            this.dm().call("flush", &[])?;

            same_collection2b.set("id", ids.at(2)?)?;
            same_collection2b.set("name", "Second entry in SameCollection2")?;
            same_collection2b.set("w00t", "!!")?;
            this.dm().call("persist", args![same_collection2b])?;
            this.dm().call("flush", &[])?;

            this.uow().call("computeChangeSets", &[])?;

            let qb = this
                .dm()
                .call("createQueryBuilder", args![SAME_COLLECTION2])?;
            qb.call("field", args!["id"])?
                .call("in", args![ids])?
                .call("select", args!["id"])?
                .call("hydrate", args![false])?;
            let query = qb.call("getQuery", &[])?;
            let debug = query.call("debug", args!["query"])?;
            let results = query.call("execute", &[])?;

            assert_instance_of(ITERATOR, &results);

            let target_class = this
                .dm()
                .call("getClassMetadata", args![SAME_COLLECTION2])?;
            let identifier1 = target_class.call("getDatabaseIdentifierValue", args![ids.at(1)?])?;

            assert_equals(&identifier1, debug.at("_id")?.at("$in")?.at(1)?);

            assert_count(2, results.call("toArray", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testPrepareUpdateDataDoesNotIncludeId() {
    run(&TEST, "testPrepareUpdateDataDoesNotIncludeId", |this| {
        let mut article = new(CMS_ARTICLE, &[])?;
        article.set("topic", "persistence builder test")?;
        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        article = this
            .dm()
            .call("getRepository", args![get_class(args![article])?])?
            .call("find", args![article.get("id")?])?;
        article.set("id", Value::Null)?;
        article.set("topic", "test")?;

        this.uow().call("computeChangeSets", &[])?;
        let data = this.get("pb")?.call("prepareUpdateData", args![article])?;
        assert_false(isset(|| Ok(data.at("$unset")?.at("_id")?)));
        Ok(())
    });
}

#[test]
fn testPrepareInsertDataWithCreatedReferenceOne() {
    run(
        &TEST,
        "testPrepareInsertDataWithCreatedReferenceOne",
        |this| {
            let article = new(CMS_ARTICLE, &[])?;
            article.set("title", "persistence builder test")?;
            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;
            let comment = new(CMS_COMMENT, &[])?;
            comment.set("article", &article)?;

            this.dm().call("persist", args![comment])?;
            this.uow().call("computeChangeSets", &[])?;

            let expected_data = array! { "article" => array! { "$id" => new(OBJECT_ID, args![article.get("id")?])?, "$ref" => "CmsArticle" }, "nullableField" => Value::Null };
            assertDocumentInsertData(
                this,
                args![
                    expected_data,
                    this.get("pb")?.call("prepareInsertData", args![comment])?
                ],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testPrepareInsertDataWithFetchedReferenceOne() {
    run(
        &TEST,
        "testPrepareInsertDataWithFetchedReferenceOne",
        |this| {
            let mut article = new(CMS_ARTICLE, &[])?;
            article.set("title", "persistence builder test")?;
            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            article = this.dm().call(
                "find",
                args![get_class(args![article])?, article.get("id")?],
            )?;
            let comment = new(CMS_COMMENT, &[])?;
            comment.set("article", &article)?;

            this.dm().call("persist", args![comment])?;
            this.uow().call("computeChangeSets", &[])?;

            let expected_data = array! { "article" => array! { "$id" => new(OBJECT_ID, args![article.get("id")?])?, "$ref" => "CmsArticle" }, "nullableField" => Value::Null };
            assertDocumentInsertData(
                this,
                args![
                    expected_data,
                    this.get("pb")?.call("prepareInsertData", args![comment])?
                ],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testPrepareUpsertData() {
    run(&TEST, "testPrepareUpsertData", |this| {
        let mut article = new(CMS_ARTICLE, &[])?;
        article.set("title", "persistence builder test")?;
        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        article = this.dm().call(
            "find",
            args![get_class(args![article])?, article.get("id")?],
        )?;
        let comment = new(CMS_COMMENT, &[])?;
        comment.set("topic", "test")?;
        comment.set("text", "text")?;
        comment.set("article", &article)?;

        this.dm().call("persist", args![comment])?;
        this.uow().call("computeChangeSets", &[])?;

        let expected_data = array! { "$set" => array! { "topic" => "test", "text" => "text", "article" => array! { "$id" => new(OBJECT_ID, args![article.get("id")?])?, "$ref" => "CmsArticle" }, "_id" => new(OBJECT_ID, args![comment.get("id")?])? }, "$setOnInsert" => array! { "nullableField" => Value::Null } };
        assert_equals(
            &expected_data,
            this.get("pb")?.call("prepareUpsertData", args![comment])?,
        );
        Ok(())
    });
}

#[test]
fn testPrepareInsertData() {
    run_with(
        &TEST,
        "testPrepareInsertData",
        &[getDocumentsAndExpectedData],
        |this, a| {
            let document = param(a, 0);
            let expected_data = param(a, 1);
            this.dm().call("persist", args![document])?;
            this.uow().call("computeChangeSets", &[])?;
            assertDocumentInsertData(
                this,
                args![
                    expected_data,
                    this.get("pb")?.call("prepareInsertData", args![document])?
                ],
            )?;
            Ok(())
        },
    );
}

// Provides data for @see PersistenceBuilderTest::testPrepareInsertData()
// Returns arrays of array(document => expected data)
fn getDocumentsAndExpectedData(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![
            new(CONFIGURABLE_PRODUCT, args!["Test Product"])?,
            array! { "name" => "Test Product" }
        ],
        array![
            new(CURRENCY, args!["USD", 1])?,
            array! { "name" => "USD", "multiplier" => 1 }
        ],
        array![new(ORDER, &[])?, array! { "products" => array![] }],
        array![new(BASKET, &[])?, array![]]
    ])
}

fn assertDocumentInsertData(_: &Case, a: &[Value]) -> R {
    let expected_data = param(a, 0);
    let mut prepared_data = param(a, 1);
    for (key_value, value) in prepared_data.each()? {
        if identical(&key_value, "_id") {
            assert_instance_of(OBJECT_ID, &value);
            continue;
        }

        assert_equals(expected_data.at(&key_value)?, &value);
    }

    if !isset(|| Ok(prepared_data.at("_id")?)) {
        fail("insert data should always contain id");
    }

    prepared_data.unset(&[at("_id")])?;
    assert_equals(
        array_keys(args![expected_data])?,
        array_keys(args![prepared_data])?,
    );
    Ok(Value::Null)
}

#[test]
fn testAdvancedQueriesOnReferenceWithDiscriminatorMap() {
    run(
        &TEST,
        "testAdvancedQueriesOnReferenceWithDiscriminatorMap",
        |this| {
            let article = new(CMS_ARTICLE, &[])?;
            article.set("id", "4f8373f952fbfe7411000001")?;
            article.set("title", "advanced queries test")?;
            this.dm().call("persist", args![article])?;
            this.dm().call("flush", &[])?;

            let comment = new(CMS_COMMENT, &[])?;
            comment.set("id", "4f8373f952fbfe7411000002")?;
            comment.set("article", &article)?;
            this.dm().call("persist", args![comment])?;
            this.dm().call("flush", &[])?;

            this.uow().call("computeChangeSets", &[])?;

            let article_id = article.get("id")?;
            let comment_id = comment.get("id")?;

            let qb = this.dm().call("createQueryBuilder", args![CMS_COMMENT])?;
            qb.call("field", args!["article.id"])?
                .call("in", args![array![article_id]])?;
            let query = qb.call("getQuery", &[])?;
            let results = query.call("execute", &[])?;

            assert_instance_of(ITERATOR, &results);

            let single_result = query.call("getSingleResult", &[])?;
            assert_instance_of(CMS_COMMENT, &single_result);

            assert_equals(&comment_id, single_result.get("id")?);

            assert_instance_of(CMS_ARTICLE, single_result.get("article")?);

            assert_equals(&article_id, single_result.get("article")?.get("id")?);
            assert_count(1, results.call("toArray", &[])?);
            Ok(())
        },
    );
}

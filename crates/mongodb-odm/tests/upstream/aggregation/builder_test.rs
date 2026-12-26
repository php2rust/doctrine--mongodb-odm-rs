//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/BuilderTest.php

use crate::php::*;

const BLOG_POST: &str = "Documents\\BlogPost";
const TEST_STAGE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\TestStage";
const BLOG_TAG_AGGREGATION: &str = "Documents\\BlogTagAggregation";
const ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\Iterator";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const AGGREGATION: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Aggregation";
const ARTICLE: &str = "Documents\\Article";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const CMS_COMMENT: &str = "Documents\\CmsComment";
const GUEST_SERVER: &str = "Documents\\GuestServer";
const UNREWINDABLE_ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\UnrewindableIterator";
const CACHING_ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\CachingIterator";
const TAG: &str = "Documents\\Tag";
const STAGE: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage";

/// The classes of the file.
pub fn declare() {
    class(TEST_STAGE)
        .extends(STAGE)
        .method("getExpression", |_, _| Ok(array! { "$foo" => "bar" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\BuilderTest",
    ..TestClass::BASE
};

#[test]
fn testGetPipeline() {
    run(&TEST, "testGetPipeline", |this| {
        let point = array! { "type" => "Point", "coordinates" => array![0, 0] };

        let expected_pipeline = array![
            array! { "$geoNear" => array! { "near" => point, "spherical" => true, "distanceField" => "distance", "query" => array! { "hasCoordinates" => array! { "$exists" => true }, "username" => "foo" }, "num" => 10 } },
            array! { "$match" => array! { "$or" => array![array! { "username" => "admin" }, array! { "username" => "administrator" }], "group" => array! { "$in" => array!["a", "b"] } } },
            array! { "$sample" => array! { "size" => 10 } },
            array! { "$lookup" => array! { "from" => "orders", "localField" => "_id", "foreignField" => "user.$id", "as" => "orders" } },
            array! { "$unwind" => "a" },
            array! { "$unwind" => "b" },
            array! { "$redact" => array! { "$cond" => array! { "if" => array! { "$lte" => array!["$accessLevel", 3] }, "then" => "$$KEEP", "else" => "$$REDACT" } } },
            array! { "$project" => array! { "_id" => false, "user" => true, "amount" => true, "invoiceAddress" => true, "deliveryAddress" => array! { "$cond" => array! { "if" => array! { "$and" => array![array! { "$eq" => array!["$useAlternateDeliveryAddress", true] }, array! { "$ne" => array!["$deliveryAddress", Value::Null] }] }, "then" => "$deliveryAddress", "else" => "$invoiceAddress" } } } },
            array! { "$group" => array! { "_id" => "$user", "numOrders" => array! { "$sum" => 1 }, "amount" => array! { "total" => array! { "$sum" => "$amount" }, "avg" => array! { "$avg" => "$amount" } } } },
            array! { "$sort" => array! { "totalAmount" => 0 } },
            array! { "$sort" => array! { "numOrders" => -1, "avgAmount" => 1 } },
            array! { "$limit" => 5 },
            array! { "$skip" => 2 },
            array! { "$foo" => "bar" },
            array! { "$out" => "collectionName" }
        ];

        let builder = this
            .dm()
            .call("createAggregationBuilder", args![BLOG_POST])?;
        builder
            .call("geoNear", args![point])?
            .call("distanceField", args!["distance"])?
            .call("limit", args![10])?
            .call("field", args!["hasCoordinates"])?
            .call("exists", args![true])?
            .call("field", args!["username"])?
            .call("equals", args!["foo"])?
            .call("match", &[])?
            .call("field", args!["group"])?
            .call("in", args![array!["a", "b"]])?
            .call(
                "addOr",
                args![
                    builder
                        .call("matchExpr", &[])?
                        .call("field", args!["username"])?
                        .call("equals", args!["admin"])?
                ],
            )?
            .call(
                "addOr",
                args![
                    builder
                        .call("matchExpr", &[])?
                        .call("field", args!["username"])?
                        .call("equals", args!["administrator"])?
                ],
            )?
            .call("sample", args![10])?
            .call("lookup", args!["orders"])?
            .call("localField", args!["_id"])?
            .call("foreignField", args!["user.$id"])?
            .call("alias", args!["orders"])?
            .call("unwind", args!["a"])?
            .call("unwind", args!["b"])?
            .call("redact", &[])?
            .call(
                "cond",
                args![
                    builder
                        .call("expr", &[])?
                        .call("lte", args!["$accessLevel", 3])?,
                    "$$KEEP",
                    "$$REDACT"
                ],
            )?
            .call("project", &[])?
            .call("excludeFields", args![array!["_id"]])?
            .call(
                "includeFields",
                args![array!["user", "amount", "invoiceAddress"]],
            )?
            .call("field", args!["deliveryAddress"])?
            .call(
                "cond",
                args![
                    builder
                        .call("expr", &[])?
                        .call(
                            "addAnd",
                            args![
                                builder
                                    .call("expr", &[])?
                                    .call("eq", args!["$useAlternateDeliveryAddress", true])?
                            ]
                        )?
                        .call(
                            "addAnd",
                            args![
                                builder
                                    .call("expr", &[])?
                                    .call("ne", args!["$deliveryAddress", Value::Null])?
                            ]
                        )?,
                    "$deliveryAddress",
                    "$invoiceAddress"
                ],
            )?
            .call("group", &[])?
            .call("field", args!["_id"])?
            .call("expression", args!["$user"])?
            .call("field", args!["numOrders"])?
            .call("sum", args![1])?
            .call("field", args!["amount"])?
            .call(
                "expression",
                args![
                    builder
                        .call("expr", &[])?
                        .call("field", args!["total"])?
                        .call("sum", args!["$amount"])?
                        .call("field", args!["avg"])?
                        .call("avg", args!["$amount"])?
                ],
            )?
            .call("sort", args!["totalAmount"])?
            .call(
                "sort",
                args![array! { "numOrders" => "desc", "avgAmount" => "asc" }],
            )?
            .call("limit", args![5])?
            .call("skip", args![2])?
            .call("addStage", args![new(TEST_STAGE, args![builder])?])?
            .call("out", args!["collectionName"])?;

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testAggregationBuilder() {
    run(&TEST, "testAggregationBuilder", |this| {
        insertTestData(this, &[])?;

        let builder = this
            .dm()
            .call("createAggregationBuilder", args![BLOG_POST])?;

        let result_cursor = builder
            .call("hydrate", args![BLOG_TAG_AGGREGATION])?
            .call("unwind", args!["$tags"])?
            .call("group", &[])?
            .call("field", args!["id"])?
            .call("expression", args!["$tags"])?
            .call("field", args!["numPosts"])?
            .call("sum", args![1])?
            .call("sort", args!["numPosts", "desc"])?
            .call("getAggregation", &[])?
            .call("execute", &[])?;

        assert_instance_of(ITERATOR, &result_cursor);

        let results = result_cursor.call("toArray", &[])?;
        assert_count(2, &results);
        assert_instance_of(BLOG_TAG_AGGREGATION, results.at(0)?);

        assert_same("baseball", results.at(0)?.get("tag")?.get("name")?);
        assert_same(3, results.at(0)?.get("numPosts")?);
        Ok(())
    });
}

#[test]
fn testAggregationBuilderResetHydration() {
    run(&TEST, "testAggregationBuilderResetHydration", |this| {
        insertTestData(this, &[])?;

        let builder = this
            .dm()
            .call("createAggregationBuilder", args![BLOG_POST])?
            .call("hydrate", args![BLOG_TAG_AGGREGATION])?;

        let result_cursor = builder
            .call("hydrate", args![Value::Null])?
            .call("unwind", args!["$tags"])?
            .call("group", &[])?
            .call("field", args!["id"])?
            .call("expression", args!["$tags"])?
            .call("field", args!["numPosts"])?
            .call("sum", args![1])?
            .call("sort", args!["numPosts", "desc"])?
            .call("getAggregation", &[])?
            .call("getIterator", &[])?;

        assert_instance_of(ITERATOR, &result_cursor);

        let results = result_cursor.call("toArray", &[])?;
        assert_count(2, &results);
        assert_is_array(results.at(0)?);
        assert_instance_of(OBJECT_ID, results.at(0)?.at("_id")?.at("$id")?);
        assert_same("Tag", results.at(0)?.at("_id")?.at("$ref")?);
        assert_same(3, results.at(0)?.at("numPosts")?);
        Ok(())
    });
}

#[test]
fn testGetAggregation() {
    run(&TEST, "testGetAggregation", |this| {
        insertTestData(this, &[])?;

        let builder = this
            .dm()
            .call("createAggregationBuilder", args![BLOG_POST])?;

        let aggregation = builder
            .call("hydrate", args![BLOG_TAG_AGGREGATION])?
            .call("unwind", args!["$tags"])?
            .call("group", &[])?
            .call("field", args!["id"])?
            .call("expression", args!["$tags"])?
            .call("field", args!["numPosts"])?
            .call("sum", args![1])?
            .call("sort", args!["numPosts", "desc"])?
            .call("getAggregation", &[])?;

        assert_instance_of(AGGREGATION, &aggregation);

        let result_cursor = aggregation.call("getIterator", &[])?;

        assert_instance_of(ITERATOR, &result_cursor);

        let results = result_cursor.call("toArray", &[])?;
        assert_count(2, &results);
        assert_instance_of(BLOG_TAG_AGGREGATION, results.at(0)?);

        assert_same("baseball", results.at(0)?.get("tag")?.get("name")?);
        assert_same(3, results.at(0)?.get("numPosts")?);
        Ok(())
    });
}

#[test]
fn testPipelineConvertsTypes() {
    run(&TEST, "testPipelineConvertsTypes", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![ARTICLE])?;
        let date_time = new(DATE_TIME_IMMUTABLE, args!["2000-01-01T00:00Z"])?;
        builder
            .call("group", &[])?
            .call("field", args!["id"])?
            .call(
                "expression",
                args![
                    builder.call("expr", &[])?.call(
                        "cond",
                        args![
                            builder
                                .call("expr", &[])?
                                .call("lt", args!["$createdAt", date_time])?,
                            true,
                            false
                        ]
                    )?
                ],
            )?
            .call("field", args!["numPosts"])?
            .call("sum", args![1])?
            .call("replaceRoot", &[])?
            .call("field", args!["isToday"])?
            .call("eq", args!["$createdAt", date_time])?;

        let expected_pipeline = array![
            array! { "$group" => array! { "_id" => array! { "$cond" => array! { "if" => array! { "$lt" => array!["$createdAt", new(UTC_DATE_TIME, args![date_time])?] }, "then" => true, "else" => false } }, "numPosts" => array! { "$sum" => 1 } } },
            array! { "$replaceRoot" => array! { "newRoot" => array! { "isToday" => array! { "$eq" => array!["$createdAt", new(UTC_DATE_TIME, args![date_time])?] } } } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testFieldNameConversion() {
    run(&TEST, "testFieldNameConversion", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![CMS_COMMENT])?;
        builder
            .call("match", &[])?
            .call("field", args!["authorIp"])?
            .call("notEqual", args!["127.0.0.1"])?
            .call("project", &[])?
            .call("includeFields", args![array!["authorIp"]])?
            .call("unwind", args!["authorIp"])?
            .call("sort", args!["authorIp", "asc"])?
            .call("replaceRoot", args!["$authorIp"])?;

        let expected_pipeline = array![
            array! { "$match" => array! { "ip" => array! { "$ne" => "127.0.0.1" } } },
            array! { "$project" => array! { "ip" => true } },
            array! { "$unwind" => "ip" },
            array! { "$sort" => array! { "ip" => 1 } },
            array! { "$replaceRoot" => array! { "newRoot" => "$ip" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testBuilderAppliesFilterAndDiscriminatorWithMatchStage() {
    run(
        &TEST,
        "testBuilderAppliesFilterAndDiscriminatorWithMatchStage",
        |this| {
            this.dm()
                .call("getFilterCollection", &[])?
                .call("enable", args!["testFilter"])?;
            let filter = this
                .dm()
                .call("getFilterCollection", &[])?
                .call("getFilter", args!["testFilter"])?;
            filter.call("setParameter", args!["class", GUEST_SERVER])?;
            filter.call("setParameter", args!["field", "filtered"])?;
            filter.call("setParameter", args!["value", true])?;

            let builder = this
                .dm()
                .call("createAggregationBuilder", args![GUEST_SERVER])?;
            builder
                .call("project", &[])?
                .call("excludeFields", args![array!["_id"]])?;

            let expected_pipeline = array![
                array! { "$match" => array! { "$and" => array![array! { "stype" => "server_guest" }, array! { "filtered" => true }] } },
                array! { "$project" => array! { "_id" => false } }
            ];

            assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testBuilderMergeFilterAndDiscriminatorWithMatchStage() {
    run(
        &TEST,
        "testBuilderMergeFilterAndDiscriminatorWithMatchStage",
        |this| {
            this.dm()
                .call("getFilterCollection", &[])?
                .call("enable", args!["testFilter"])?;
            let filter = this
                .dm()
                .call("getFilterCollection", &[])?
                .call("getFilter", args!["testFilter"])?;
            filter.call("setParameter", args!["class", GUEST_SERVER])?;
            filter.call("setParameter", args!["field", "filtered"])?;
            filter.call("setParameter", args!["value", true])?;

            let builder = this
                .dm()
                .call("createAggregationBuilder", args![GUEST_SERVER])?;
            builder.call("match", &[])?.call("text", args!["Paul"])?;

            let expected_pipeline = array![
                array! { "$match" => array! { "$and" => array![array! { "stype" => "server_guest", "$text" => array! { "$search" => "Paul" } }, array! { "filtered" => true }] } }
            ];

            assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testBuilderAppliesFilterAndDiscriminatorWithGeoNearStage() {
    run(
        &TEST,
        "testBuilderAppliesFilterAndDiscriminatorWithGeoNearStage",
        |this| {
            this.dm()
                .call("getFilterCollection", &[])?
                .call("enable", args!["testFilter"])?;
            let filter = this
                .dm()
                .call("getFilterCollection", &[])?
                .call("getFilter", args!["testFilter"])?;
            filter.call("setParameter", args!["class", GUEST_SERVER])?;
            filter.call("setParameter", args!["field", "filtered"])?;
            filter.call("setParameter", args!["value", true])?;

            let builder = this
                .dm()
                .call("createAggregationBuilder", args![GUEST_SERVER])?;
            builder.call("geoNear", args![0, 0])?;

            let expected_pipeline = array![
                array! { "$geoNear" => array! { "near" => array![0, 0], "spherical" => false, "distanceField" => Value::Null, "query" => array! { "$and" => array![array! { "stype" => "server_guest" }, array! { "filtered" => true }] } } }
            ];

            assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testBuilderWithOutStageReturnsNoData() {
    run(&TEST, "testBuilderWithOutStageReturnsNoData", |this| {
        insertTestData(this, &[])?;

        let builder = this
            .dm()
            .call("createAggregationBuilder", args![BLOG_POST])?;
        builder.call("out", args!["sampleCollection"])?;

        let result = builder
            .call("getAggregation", &[])?
            .call("getIterator", &[])?;
        assert_empty(&result);
        Ok(())
    });
}

#[test]
fn testBuilderWithIndexStatsStageDoesNotApplyFilters() {
    run(
        &TEST,
        "testBuilderWithIndexStatsStageDoesNotApplyFilters",
        |this| {
            let builder = this
                .dm()
                .call("createAggregationBuilder", args![BLOG_POST])?
                .call("indexStats", &[])?;

            assert_same(
                "$indexStats",
                array_keys(args![builder.call("getPipeline", &[])?.at(0)?])?.at(0)?,
            );
            Ok(())
        },
    );
}

#[test]
fn testEmptyMatchStageIsSkipped() {
    run(&TEST, "testEmptyMatchStageIsSkipped", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![BLOG_POST])?
            .call("match", &[])?
            .call("field", args!["foo"])?
            .call("equals", args!["bar"])?
            .call("match", &[])?
            .call("match", &[])?
            .call("field", args!["baz"])?
            .call("equals", args!["qux"])?;

        assert_same(
            array![
                array! { "$match" => array! { "foo" => "bar" } },
                array! { "$match" => array! { "baz" => "qux" } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testExecute() {
    run_with(
        &TEST,
        "testExecute",
        &[|_, _| {
            Ok(array![
                array![false, UNREWINDABLE_ITERATOR],
                array![true, CACHING_ITERATOR]
            ])
        }],
        |this, a| {
            let rewindable = param(a, 0);
            let iterator_class = param(a, 1);
            let builder = this
                .dm()
                .call("createAggregationBuilder", args![BLOG_POST])?
                .call("match", &[])?
                .call("rewindable", args![rewindable])?;

            let iterator = builder.call("getAggregation", &[])?.call("execute", &[])?;
            assert_instance_of(&text(&iterator_class), &iterator);
            Ok(())
        },
    );
}

#[test]
fn testNonRewindableBuilder() {
    run(&TEST, "testNonRewindableBuilder", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![BLOG_POST])?
            .call("match", &[])?
            .call("rewindable", args![false])?;

        let iterator = builder.call("getAggregation", &[])?.call("execute", &[])?;
        assert_instance_of(UNREWINDABLE_ITERATOR, &iterator);
        Ok(())
    });
}

fn insertTestData(this: &Case, _: &[Value]) -> R {
    let baseball_tag = new(TAG, args!["baseball"])?;
    let football_tag = new(TAG, args!["football"])?;

    let mut blog_post = new(BLOG_POST, &[])?;
    blog_post.set("name", "Test 1")?;
    blog_post.call("addTag", args![baseball_tag])?;
    this.dm().call("persist", args![blog_post])?;

    blog_post = new(BLOG_POST, &[])?;
    blog_post.set("name", "Test 2")?;
    blog_post.call("addTag", args![baseball_tag])?;
    this.dm().call("persist", args![blog_post])?;

    blog_post = new(BLOG_POST, &[])?;
    blog_post.set("name", "Test 3")?;
    blog_post.call("addTag", args![football_tag])?;
    this.dm().call("persist", args![blog_post])?;

    blog_post = new(BLOG_POST, &[])?;
    blog_post.set("name", "Test 4")?;
    blog_post.call("addTag", args![baseball_tag])?;
    blog_post.call("addTag", args![football_tag])?;
    this.dm().call("persist", args![blog_post])?;

    this.dm().call("flush", &[])?;
    this.dm().call("clear", &[])?;
    Ok(Value::Null)
}

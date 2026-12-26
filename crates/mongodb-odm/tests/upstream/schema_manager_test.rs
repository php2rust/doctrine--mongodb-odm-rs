//! Upstream: doctrine/mongodb-odm tests/Tests/SchemaManagerTest.php

use crate::php::{mocks, test_case as base, *};

const CMS_ADDRESS: &str = "Documents\\CmsAddress";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";
const CMS_COMMENT: &str = "Documents\\CmsComment";
const CMS_PRODUCT: &str = "Documents\\CmsProduct";
const COMMENT: &str = "Documents\\Comment";
const PLACE: &str = "Documents\\Place";
const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
const SHARDED_ONE: &str = "Documents\\Sharded\\ShardedOne";
const SHARDED_ONE_WITH_DIFFERENT_KEY: &str = "Documents\\Sharded\\ShardedOneWithDifferentKey";
const AUTO_EMBEDDING_ARTICLE: &str = "Documents\\AutoEmbeddingArticle";
const VECTOR_EMBEDDING: &str = "Documents\\VectorEmbedding";
const USER_NAME: &str = "Documents\\UserName";
const CLIENT: &str = "MongoDB\\Client";
const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";
const EVENT_MANAGER: &str = "Doctrine\\Common\\EventManager";
const WRITE_CONCERN: &str = "MongoDB\\Driver\\WriteConcern";
const FILE: &str = "Documents\\File";
const SCHEMA_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\SchemaException";
const ARRAY_ITERATOR: &str = "ArrayIterator";
const SCHEMA_VALIDATED: &str = "Documents\\SchemaValidated";
const DOCUMENT: &str = "MongoDB\\BSON\\Document";
const CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN: &str = "warn";
const CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_MODERATE: &str = "moderate";
const BASE_DOCUMENT: &str = "Documents\\BaseDocument";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const CLASS_METADATA_SCHEMA_VALIDATION_ACTION_ERROR: &str = "error";
const CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_STRICT: &str = "strict";
const TIME_SERIES_DOCUMENT: &str = "Documents\\TimeSeries\\TimeSeriesDocument";
const GRANULARITY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\TimeSeries\\Granularity";
const TOURNAMENT: &str = "Documents\\Tournament\\Tournament";
const CLASS_METADATA_INHERITANCE_TYPE_SINGLE_COLLECTION: i64 = 2;
const INDEX_INFO: &str = "MongoDB\\Model\\IndexInfo";
const BUCKET: &str = "MongoDB\\GridFS\\Bucket";
const COLLECTION: &str = "MongoDB\\Collection";
const DATABASE: &str = "MongoDB\\Database";
const CALLBACK: &str = "PHPUnit\\Framework\\Constraint\\Callback";
const ARRAY_HAS_KEY: &str = "PHPUnit\\Framework\\Constraint\\ArrayHasKey";
const IS_EQUAL: &str = "PHPUnit\\Framework\\Constraint\\IsEqual";
const COMMAND_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\CommandException";
const INDEX_INFO_ITERATOR: &str = "MongoDB\\Model\\IndexInfoIterator";
const INDEX_INFO_ITERATOR_ITERATOR: &str = "MongoDB\\Model\\IndexInfoIteratorIterator";
const COLLECTION_INFO_ITERATOR: &str = "MongoDB\\Model\\CollectionInfoIterator";
const COLLECTION_INFO_COMMAND_ITERATOR: &str = "MongoDB\\Model\\CollectionInfoCommandIterator";
const COLLECTION_INFO: &str = "MongoDB\\Model\\CollectionInfo";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\SchemaManagerTest",
    set_up: setUp,
    tear_down: tearDown,
    properties,
    ..TestClass::BASE
};

fn properties(this: &Case, _: &[Value]) -> R {
    this.set(
        "indexedClasses",
        array![
            CMS_ADDRESS,
            CMS_ARTICLE,
            CMS_COMMENT,
            CMS_PRODUCT,
            COMMENT,
            PLACE,
            SIMPLE_REFERENCE_USER,
            SHARDED_ONE,
            SHARDED_ONE_WITH_DIFFERENT_KEY
        ],
    )?;
    this.set("searchIndexedClasses", array! { AUTO_EMBEDDING_ARTICLE => array!["default"], CMS_ADDRESS => array!["default"], CMS_ARTICLE => array!["search_articles"], VECTOR_EMBEDDING => array!["default", "vector_int"] })?;
    this.set("views", array![USER_NAME])?;
    this.set("documentCollections", array![])?;
    this.set("documentBuckets", array![])?;
    this.set("documentDatabases", array![])?;
    Ok(Value::Null)
}

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    let client = mocks::create_mock(CLIENT);
    this.set(
        "dm",
        call_static(
            DOCUMENT_MANAGER,
            "create",
            args![
                client,
                this.dm().call("getConfiguration", &[])?,
                mocks::create_mock(EVENT_MANAGER)
            ],
        )?,
    )?;

    for (_, cm) in this
        .dm()
        .call("getMetadataFactory", &[])?
        .call("getAllMetadata", &[])?
        .each()?
    {
        if (cm.get("isMappedSuperclass")?.is_truthy() || cm.get("isEmbeddedDocument")?.is_truthy())
            || cm.get("isQueryResultDocument")?.is_truthy()
        {
            continue;
        }

        if cm.get("isFile")?.is_truthy() {
            this.write(
                &[
                    property_step("documentBuckets"),
                    at(cm.call("getBucketName", &[])?),
                ],
                getMockBucket(this, &[])?,
            )?;
        } else {
            this.write(
                &[
                    property_step("documentCollections"),
                    at(cm.call("getCollection", &[])?),
                ],
                getMockCollection(this, args![cm.call("getCollection", &[])?])?,
            )?;
        }

        if !isset(|| {
            Ok(this
                .get("documentDatabases")?
                .at(getDatabaseName(this, args![cm])?)?)
        }) {
            this.write(
                &[
                    property_step("documentDatabases"),
                    at(getDatabaseName(this, args![cm])?),
                ],
                getMockDatabase(this, &[])?,
            )?;
        }
    }

    client.call("method", args!["getDatabase"])?.call(
        "willReturnCallback",
        args![{
            let this = this.clone();
            closure(move |a| {
                let db = param(a, 0);
                let this = &this;
                this.get("documentDatabases")?.at(&db)
            })
        }],
    )?;

    this.set("schemaManager", this.dm().call("getSchemaManager", &[])?)?;
    Ok(Value::Null)
}

fn tearDown(_: &Case, _: &[Value]) -> R {
    // do not call parent, client here is mocked and there's nothing to tidy up in the database
    Ok(Value::Null)
}

fn getWriteOptions(_: &Case, _: &[Value]) -> R {
    let write_concern = new(WRITE_CONCERN, args![1, 500, true])?;

    Ok(
        array! { "noWriteOption" => array! { "expectedWriteOptions" => array![], "maxTimeMs" => Value::Null, "writeConcern" => Value::Null }, "onlyMaxTimeMs" => array! { "expectedWriteOptions" => array! { "maxTimeMs" => 1000 }, "maxTimeMs" => 1000, "writeConcern" => Value::Null }, "onlyWriteConcern" => array! { "expectedWriteOptions" => array! { "writeConcern" => write_concern }, "maxTimeMs" => Value::Null, "writeConcern" => write_concern }, "maxTimeMsAndWriteConcern" => array! { "expectedWriteOptions" => array! { "maxTimeMs" => 1000, "writeConcern" => write_concern }, "maxTimeMs" => 1000, "writeConcern" => write_concern } },
    )
}

fn getIndexCreationWriteOptions(this: &Case, _: &[Value]) -> R {
    let original_options_with_background = array_map(args![
        closure(|a| {
            let mut arguments = param(a, 0);
            arguments.write(&[at("expectedWriteOptions"), at("background")], false)?;

            Ok(arguments.clone())
        }),
        getWriteOptions(this, &[])?
    ])?;

    ops::add(
        &original_options_with_background.clone(),
        &array! { "backgroundOptionSet" => array! { "expectedWriteOptions" => array! { "background" => true }, "maxTimeMs" => Value::Null, "writeConcern" => Value::Null, "background" => true } },
    )
}

#[test]
fn testEnsureIndexes() {
    run_with(
        &TEST,
        "testEnsureIndexes",
        &[getIndexCreationWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let background = param_or(a, 3, false);
            let indexed_collections = array_map(args![
                {
                    let this = this.clone();
                    closure(move |a| {
                        let fqcn = param(a, 0);
                        let this = &this;
                        this.dm()
                            .call("getClassMetadata", args![fqcn])?
                            .call("getCollection", &[])
                    })
                },
                this.get("indexedClasses")?
            ])?;
            for (collection_name, collection) in this.get("documentCollections")?.each()? {
                if in_array(args![collection_name, indexed_collections])?.is_truthy() {
                    collection
                        .call("expects", args![mocks::at_least_once()])?
                        .call("method", args!["createIndex"])?
                        .call(
                            "with",
                            args![
                                constraint("anything", &[]),
                                writeOptions(this, args![expected_write_options])?
                            ],
                        )?;
                } else {
                    collection
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["createIndex"])?;
                }
            }

            for (class_value, bucket) in this.get("documentBuckets")?.each()? {
                let files_collection = bucket.call("getFilesCollection", &[])?;

                let chunks_collection = bucket.call("getChunksCollection", &[])?;

                files_collection
                    .call("method", args!["listIndexes"])?
                    .call("willReturn", args![createIndexIterator(this, &[])?])?;
                files_collection
                    .call("expects", args![mocks::at_least_once()])?
                    .call("method", args!["createIndex"])?
                    .call(
                        "with",
                        args![
                            array! { "filename" => 1, "uploadDate" => 1 },
                            writeOptions(this, args![expected_write_options])?
                        ],
                    )?;

                chunks_collection
                    .call("method", args!["listIndexes"])?
                    .call("willReturn", args![createIndexIterator(this, &[])?])?;
                chunks_collection
                    .call("expects", args![mocks::at_least_once()])?
                    .call("method", args!["createIndex"])?
                    .call(
                        "with",
                        args![
                            array! { "files_id" => 1, "n" => 1 },
                            writeOptions(
                                this,
                                args![ops::add(
                                    &array! { "unique" => true },
                                    &expected_write_options.clone()
                                )?]
                            )?
                        ],
                    )?;
            }

            this.get("schemaManager")?.call(
                "ensureIndexes",
                args![max_time_ms, write_concern, background],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testEnsureDocumentIndexes() {
    run_with(
        &TEST,
        "testEnsureDocumentIndexes",
        &[getIndexCreationWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let background = param_or(a, 3, false);
            let cms_article_collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_ARTICLE])?
                .call("getCollection", &[])?;
            for (collection_name, collection) in this.get("documentCollections")?.each()? {
                if identical(&collection_name, &cms_article_collection_name) {
                    collection
                        .call("expects", args![mocks::once()])?
                        .call("method", args!["createIndex"])?
                        .call(
                            "with",
                            args![
                                constraint("anything", &[]),
                                writeOptions(this, args![expected_write_options])?
                            ],
                        )?;
                } else {
                    collection
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["createIndex"])?;
                }
            }

            this.get("schemaManager")?.call(
                "ensureDocumentIndexes",
                args![CMS_ARTICLE, max_time_ms, write_concern, background],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testEnsureDocumentIndexesForGridFSFile() {
    run_with(
        &TEST,
        "testEnsureDocumentIndexesForGridFSFile",
        &[getIndexCreationWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let background = param_or(a, 3, false);
            for (class_value, collection) in this.get("documentCollections")?.each()? {
                collection
                    .call("expects", args![mocks::never()])?
                    .call("method", args!["createIndex"])?;
            }

            let file_bucket = this
                .dm()
                .call("getClassMetadata", args![FILE])?
                .call("getBucketName", &[])?;
            for (class_value, bucket) in this.get("documentBuckets")?.each()? {
                let files_collection = bucket.call("getFilesCollection", &[])?;

                let chunks_collection = bucket.call("getChunksCollection", &[])?;

                if identical(&class_value, &file_bucket) {
                    files_collection
                        .call("method", args!["listIndexes"])?
                        .call("willReturn", args![createIndexIterator(this, &[])?])?;
                    files_collection
                        .call("expects", args![mocks::once()])?
                        .call("method", args!["createIndex"])?
                        .call(
                            "with",
                            args![
                                array! { "filename" => 1, "uploadDate" => 1 },
                                writeOptions(this, args![expected_write_options])?
                            ],
                        )?;

                    chunks_collection
                        .call("method", args!["listIndexes"])?
                        .call("willReturn", args![createIndexIterator(this, &[])?])?;
                    chunks_collection
                        .call("expects", args![mocks::once()])?
                        .call("method", args!["createIndex"])?
                        .call(
                            "with",
                            args![
                                array! { "files_id" => 1, "n" => 1 },
                                writeOptions(
                                    this,
                                    args![ops::add(
                                        &array! { "unique" => true },
                                        &expected_write_options.clone()
                                    )?]
                                )?
                            ],
                        )?;
                } else {
                    files_collection
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["createIndex"])?;
                    chunks_collection
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["createIndex"])?;
                }
            }

            this.get("schemaManager")?.call(
                "ensureDocumentIndexes",
                args![FILE, max_time_ms, write_concern, background],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testEnsureDocumentIndexesWithTwoLevelInheritance() {
    run_with(
        &TEST,
        "testEnsureDocumentIndexesWithTwoLevelInheritance",
        &[getIndexCreationWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let background = param_or(a, 3, false);
            let collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_PRODUCT])?
                .call("getCollection", &[])?;
            let collection = this.get("documentCollections")?.at(&collection_name)?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["createIndex"])?
                .call(
                    "with",
                    args![
                        constraint("anything", &[]),
                        writeOptions(this, args![expected_write_options])?
                    ],
                )?;

            this.get("schemaManager")?.call(
                "ensureDocumentIndexes",
                args![CMS_PRODUCT, max_time_ms, write_concern, background],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testUpdateDocumentIndexesShouldCreateMappedIndexes() {
    run_with(
        &TEST,
        "testUpdateDocumentIndexesShouldCreateMappedIndexes",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_ARTICLE])?
                .call("getCollection", &[])?;
            let collection = this.get("documentCollections")?.at(&collection_name)?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["listIndexes"])?
                .call("willReturn", args![createIndexIterator(this, &[])?])?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["createIndex"])?
                .call(
                    "with",
                    args![
                        constraint("anything", &[]),
                        writeOptions(this, args![expected_write_options])?
                    ],
                )?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args!["dropIndex"])?
                .call(
                    "with",
                    args![writeOptions(this, args![expected_write_options])?],
                )?;

            this.get("schemaManager")?.call(
                "updateDocumentIndexes",
                args![CMS_ARTICLE, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testUpdateDocumentIndexesShouldDeleteUnmappedIndexesBeforeCreatingMappedIndexes() {
    run_with(
        &TEST,
        "testUpdateDocumentIndexesShouldDeleteUnmappedIndexesBeforeCreatingMappedIndexes",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_ARTICLE])?
                .call("getCollection", &[])?;
            let collection = this.get("documentCollections")?.at(&collection_name)?;
            let indexes = array![
                array! { "v" => 1, "key" => array! { "topic" => -1 }, "name" => "topic_-1" }
            ];

            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["listIndexes"])?
                .call(
                    "willReturn",
                    args![createIndexIterator(this, args![indexes])?],
                )?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["createIndex"])?
                .call(
                    "with",
                    args![
                        constraint("anything", &[]),
                        writeOptions(this, args![expected_write_options])?
                    ],
                )?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["dropIndex"])?
                .call(
                    "with",
                    args![
                        constraint("anything", &[]),
                        writeOptions(this, args![expected_write_options])?
                    ],
                )?;

            this.get("schemaManager")?.call(
                "updateDocumentIndexes",
                args![CMS_ARTICLE, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testDeleteIndexes() {
    run_with(&TEST, "testDeleteIndexes", &[getWriteOptions], |this, a| {
        let expected_write_options = param(a, 0);
        let max_time_ms = param(a, 1);
        let write_concern = param(a, 2);
        let views = array_map(args![
            {
                let this = this.clone();
                closure(move |a| {
                    let fqcn = param(a, 0);
                    let this = &this;
                    this.dm()
                        .call("getClassMetadata", args![fqcn])?
                        .call("getCollection", &[])
                })
            },
            this.get("views")?
        ])?;

        for (collection_name, collection) in this.get("documentCollections")?.each()? {
            if in_array(args![collection_name, views])?.is_truthy() {
                collection
                    .call("expects", args![mocks::never()])?
                    .call("method", args!["dropIndexes"])?;
            } else {
                collection
                    .call("expects", args![mocks::at_least_once()])?
                    .call("method", args!["dropIndexes"])?
                    .call(
                        "with",
                        args![writeOptions(this, args![expected_write_options])?],
                    )?;
            }
        }

        this.get("schemaManager")?
            .call("deleteIndexes", args![max_time_ms, write_concern])?;
        Ok(())
    });
}

#[test]
fn testDeleteDocumentIndexes() {
    run_with(
        &TEST,
        "testDeleteDocumentIndexes",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let cms_article_collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_ARTICLE])?
                .call("getCollection", &[])?;
            for (collection_name, collection) in this.get("documentCollections")?.each()? {
                if identical(&collection_name, &cms_article_collection_name) {
                    collection
                        .call("expects", args![mocks::once()])?
                        .call("method", args!["dropIndexes"])?
                        .call(
                            "with",
                            args![writeOptions(this, args![expected_write_options])?],
                        )?;
                } else {
                    collection
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["dropIndexes"])?;
                }
            }

            this.get("schemaManager")?.call(
                "deleteDocumentIndexes",
                args![CMS_ARTICLE, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testSearchIndexedClassesIsComplete() {
    run(&TEST, "testSearchIndexedClassesIsComplete", |this| {
        let mut missing = array![];
        for (_, cm) in this
            .dm()
            .call("getMetadataFactory", &[])?
            .call("getAllMetadata", &[])?
            .each()?
        {
            if ((cm.get("isMappedSuperclass")?.is_truthy()
                || cm.get("isEmbeddedDocument")?.is_truthy())
                || cm.get("isQueryResultDocument")?.is_truthy())
                || cm.get("isFile")?.is_truthy()
            {
                continue;
            }

            if !cm.call("hasSearchIndexes", &[])?.is_truthy()
                || array_key_exists(args![cm.get("name")?, this.get("searchIndexedClasses")?])?
                    .is_truthy()
            {
                continue;
            }

            missing.write(&[Step::Push], cm.get("name")?)?;
        }

        assert_empty(&missing);
        Ok(())
    });
}

#[test]
fn testCreateSearchIndexes() {
    run(&TEST, "testCreateSearchIndexes", |this| {
        let mut search_indexes_per_collection_name = array![];
        for (fqcn, indexes) in this.get("searchIndexedClasses")?.each()? {
            search_indexes_per_collection_name.write(
                &[at(this
                    .dm()
                    .call("getClassMetadata", args![fqcn])?
                    .call("getCollection", &[])?)],
                &indexes,
            )?;
        }

        for (collection_name, collection) in this.get("documentCollections")?.each()? {
            if array_key_exists(args![collection_name, search_indexes_per_collection_name])?
                .is_truthy()
            {
                collection
                    .call("expects", args![mocks::once()])?
                    .call("method", args!["createSearchIndexes"])?
                    .call("with", args![constraint("anything", &[])])?
                    .call(
                        "willReturn",
                        args![search_indexes_per_collection_name.at(&collection_name)?],
                    )?;
            } else {
                collection
                    .call("expects", args![mocks::never()])?
                    .call("method", args!["createSearchIndexes"])?;
            }
        }

        this.get("schemaManager")?
            .call("createSearchIndexes", &[])?;
        Ok(())
    });
}

#[test]
fn testCreateDocumentSearchIndexesNotCreatedError() {
    run(
        &TEST,
        "testCreateDocumentSearchIndexesNotCreatedError",
        |this| {
            this.get("documentCollections")?
                .at("CmsArticle")?
                .call("expects", args![mocks::once()])?
                .call("method", args!["createSearchIndexes"])?
                .call("with", args![constraint("anything", &[])])?
                .call("willReturn", args![array!["foo"]])?;
            expect_exception(SCHEMA_EXCEPTION).message(r#"The document class "Documents\CmsArticle" is missing the following search index(es): "search_articles""#).thrown_by(|| {
this.get("schemaManager")?.call("createDocumentSearchIndexes", args![CMS_ARTICLE])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testCreateDocumentSearchIndexes() {
    run(&TEST, "testCreateDocumentSearchIndexes", |this| {
        let expected_collection_name = this
            .dm()
            .call("getClassMetadata", args![CMS_ARTICLE])?
            .call("getCollection", &[])?;
        for (collection_name, collection) in this.get("documentCollections")?.each()? {
            if identical(&collection_name, &expected_collection_name) {
                this.get("documentCollections")?.at("CmsArticle")?.call("expects", args![mocks::once()])?.call("method", args!["createSearchIndexes"])?.call("with", args![constraint("anything", &[])])?.call("willReturnCallback", args![{
                    let this = this.clone();
                    closure(move |a| {
                        let indexes = param(a, 0);
                        let this = &this;
                        assert_same(array![array! { "type" => "search", "name" => "search_articles", "definition" => array! { "mappings" => array! { "dynamic" => true, "fields" => array! { "article_title" => array! { "type" => "autocomplete" }, "text" => array! { "type" => "string" }, "not_mapped_field" => array! { "type" => "token" } } } } }], &indexes);


                        Ok(array!["search_articles"])
                    })
                }])?;
            } else {
                collection
                    .call("expects", args![mocks::never()])?
                    .call("method", args!["createSearchIndexes"])?;
            }
        }

        this.get("schemaManager")?
            .call("createDocumentSearchIndexes", args![CMS_ARTICLE])?;
        Ok(())
    });
}

#[test]
fn testCreateVectorSearchIndex() {
    run(&TEST, "testCreateVectorSearchIndex", |this| {
        let expected_collection_name = this
            .dm()
            .call("getClassMetadata", args![VECTOR_EMBEDDING])?
            .call("getCollection", &[])?;
        for (collection_name, collection) in this.get("documentCollections")?.each()? {
            if identical(&collection_name, &expected_collection_name) {
                this.get("documentCollections")?.at("vector_embeddings")?.call("expects", args![mocks::once()])?.call("method", args!["createSearchIndexes"])?.call("with", args![constraint("anything", &[])])?.call("willReturnCallback", args![{
                    let this = this.clone();
                    closure(move |a| {
                        let indexes = param(a, 0);
                        let this = &this;
                        assert_same(array![array! { "type" => "vectorSearch", "name" => "default", "definition" => array! { "fields" => array![array! { "type" => "vector", "path" => "db_vector_float", "numDimensions" => 3, "similarity" => "dotProduct" }] } }, array! { "type" => "vectorSearch", "name" => "vector_int", "definition" => array! { "fields" => array![array! { "type" => "filter", "path" => "filterField" }, array! { "type" => "filter", "path" => "not_mapped_filter" }, array! { "type" => "vector", "path" => "vectorInt", "numDimensions" => 3, "similarity" => "cosine" }] } }], &indexes);


                        Ok(array!["default", "vector_int"])
                    })
                }])?;
            } else {
                collection
                    .call("expects", args![mocks::never()])?
                    .call("method", args!["createSearchIndexes"])?;
            }
        }

        this.get("schemaManager")?
            .call("createDocumentSearchIndexes", args![VECTOR_EMBEDDING])?;
        Ok(())
    });
}

#[test]
fn testCreateDocumentSearchIndexesNotSupported() {
    run(
        &TEST,
        "testCreateDocumentSearchIndexesNotSupported",
        |this| {
            let exception_value = createSearchIndexCommandException(this, &[])?;

            let cms_article_collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_ARTICLE])?
                .call("getCollection", &[])?;
            for (collection_name, collection) in this.get("documentCollections")?.each()? {
                if identical(&collection_name, &cms_article_collection_name) {
                    collection
                        .call("expects", args![mocks::once()])?
                        .call("method", args!["createSearchIndexes"])?
                        .call("with", args![constraint("anything", &[])])?
                        .call("willThrowException", args![exception_value])?;
                } else {
                    collection
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["createSearchIndexes"])?;
                }
            }
            expect_exception_object(&exception_value).thrown_by(|| {
                this.get("schemaManager")?
                    .call("createDocumentSearchIndexes", args![CMS_ARTICLE])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testUpdateDocumentSearchIndexes() {
    run(&TEST, "testUpdateDocumentSearchIndexes", |this| {
        let collection_name = this
            .dm()
            .call("getClassMetadata", args![CMS_ARTICLE])?
            .call("getCollection", &[])?;
        let collection = this.get("documentCollections")?.at(&collection_name)?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["listSearchIndexes"])?
            .call(
                "willReturn",
                args![new(
                    ARRAY_ITERATOR,
                    args![array![
                        array! { "name" => "search_articles" },
                        array! { "name" => "foo" }
                    ]]
                )?],
            )?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["dropSearchIndex"])?
            .call("with", args!["foo"])?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["updateSearchIndex"])?
            .call(
                "with",
                args!["search_articles", constraint("anything", &[])],
            )?;

        this.get("schemaManager")?
            .call("updateDocumentSearchIndexes", args![CMS_ARTICLE])?;
        Ok(())
    });
}

#[test]
fn testUpdateDocumentSearchIndexesNotSupportedForClassWithoutSearchIndexes() {
    run(
        &TEST,
        "testUpdateDocumentSearchIndexesNotSupportedForClassWithoutSearchIndexes",
        |this| {
            // Class has no search indexes, so if the server doesn't support them we assume everything is fine
            let collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_PRODUCT])?
                .call("getCollection", &[])?;
            let collection = this.get("documentCollections")?.at(&collection_name)?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["listSearchIndexes"])?
                .call(
                    "willThrowException",
                    args![createSearchIndexCommandException(this, &[])?],
                )?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args!["dropSearchIndex"])?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args!["updateSearchIndex"])?;

            this.get("schemaManager")?
                .call("updateDocumentSearchIndexes", args![CMS_PRODUCT])?;
            Ok(())
        },
    );
}

#[test]
fn testUpdateDocumentWhenSearchNotEnabled() {
    run(&TEST, "testUpdateDocumentWhenSearchNotEnabled", |this| {
        // Class has no search indexes, so if the server doesn't support them we assume everything is fine
        let collection_name = this
            .dm()
            .call("getClassMetadata", args![CMS_PRODUCT])?
            .call("getCollection", &[])?;
        let collection = this.get("documentCollections")?.at(&collection_name)?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["listSearchIndexes"])?
            .call(
                "willThrowException",
                args![createSearchNotEnabledCommandException(this, &[])?],
            )?;
        collection
            .call("expects", args![mocks::never()])?
            .call("method", args!["dropSearchIndex"])?;
        collection
            .call("expects", args![mocks::never()])?
            .call("method", args!["updateSearchIndex"])?;

        this.get("schemaManager")?
            .call("updateDocumentSearchIndexes", args![CMS_PRODUCT])?;
        Ok(())
    });
}

#[test]
fn testUpdateDocumentSearchIndexesNotSupportedForClassWithoutSearchIndexesOnOlderServers() {
    run(
        &TEST,
        "testUpdateDocumentSearchIndexesNotSupportedForClassWithoutSearchIndexesOnOlderServers",
        |this| {
            // Class has no search indexes, so if the server doesn't support them we assume everything is fine
            let collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_PRODUCT])?
                .call("getCollection", &[])?;
            let collection = this.get("documentCollections")?.at(&collection_name)?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["listSearchIndexes"])?
                .call(
                    "willThrowException",
                    args![createSearchIndexCommandExceptionForOlderServers(this, &[])?],
                )?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args!["dropSearchIndex"])?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args!["updateSearchIndex"])?;

            this.get("schemaManager")?
                .call("updateDocumentSearchIndexes", args![CMS_PRODUCT])?;
            Ok(())
        },
    );
}

#[test]
fn testUpdateDocumentSearchIndexesNotSupportedForClassWithSearchIndexes() {
    run(
        &TEST,
        "testUpdateDocumentSearchIndexesNotSupportedForClassWithSearchIndexes",
        |this| {
            let exception_value = createSearchIndexCommandException(this, &[])?;

            // This class has search indexes, so we do expect an exception
            let collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_ARTICLE])?
                .call("getCollection", &[])?;
            let collection = this.get("documentCollections")?.at(&collection_name)?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["listSearchIndexes"])?
                .call("willThrowException", args![exception_value])?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args!["dropSearchIndex"])?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args!["updateSearchIndex"])?;
            expect_exception_object(&exception_value).thrown_by(|| {
                this.get("schemaManager")?
                    .call("updateDocumentSearchIndexes", args![CMS_ARTICLE])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testDeleteDocumentSearchIndexes() {
    run(&TEST, "testDeleteDocumentSearchIndexes", |this| {
        let collection_name = this
            .dm()
            .call("getClassMetadata", args![CMS_ARTICLE])?
            .call("getCollection", &[])?;
        let collection = this.get("documentCollections")?.at(&collection_name)?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["listSearchIndexes"])?
            .call(
                "willReturn",
                args![new(
                    ARRAY_ITERATOR,
                    args![array![array! { "name" => "default" }]]
                )?],
            )?;
        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["dropSearchIndex"])?
            .call("with", args!["default"])?;

        this.get("schemaManager")?
            .call("deleteDocumentSearchIndexes", args![CMS_ARTICLE])?;
        Ok(())
    });
}

#[test]
fn testDeleteDocumentSearchIndexesNotSupported() {
    run(
        &TEST,
        "testDeleteDocumentSearchIndexesNotSupported",
        |this| {
            let collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_ARTICLE])?
                .call("getCollection", &[])?;
            let collection = this.get("documentCollections")?.at(&collection_name)?;
            collection
                .call("expects", args![mocks::once()])?
                .call("method", args!["listSearchIndexes"])?
                .call(
                    "willThrowException",
                    args![createSearchIndexCommandException(this, &[])?],
                )?;
            collection
                .call("expects", args![mocks::never()])?
                .call("method", args!["dropSearchIndex"])?;

            this.get("schemaManager")?
                .call("deleteDocumentSearchIndexes", args![CMS_ARTICLE])?;
            Ok(())
        },
    );
}

#[test]
fn testUpdateValidators() {
    run(&TEST, "testUpdateValidators", |this| {
        let mut database_name = Value::Null;
        let mut db_commands = array![];
        for (_, cm) in this
            .dm()
            .call("getMetadataFactory", &[])?
            .call("getAllMetadata", &[])?
            .each()?
        {
            if (((cm.get("isMappedSuperclass")?.is_truthy()
                || cm.get("isEmbeddedDocument")?.is_truthy())
                || cm.get("isQueryResultDocument")?.is_truthy())
                || cm.call("isView", &[])?.is_truthy())
                || cm.get("isFile")?.is_truthy()
            {
                continue;
            }

            database_name = getDatabaseName(this, args![cm])?;
            db_commands.write(
                &[at(&database_name)],
                if !db_commands.at(&database_name)?.is_truthy() {
                    1.to_value()
                } else {
                    ops::add(&db_commands.at(&database_name)?, &1.to_value())?
                },
            )?;
        }

        for (item, nb_commands) in db_commands.each()? {
            database_name = item;
            this.get("documentDatabases")?
                .at(&database_name)?
                .call("expects", args![mocks::exactly(nb_commands)])?
                .call("method", args!["command"])?;
        }

        this.get("schemaManager")?.call("updateValidators", &[])?;
        Ok(())
    });
}

#[test]
fn testUpdateDocumentValidator() {
    run_with(
        &TEST,
        "testUpdateDocumentValidator",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let class_value = this
                .dm()
                .call("getClassMetadata", args![SCHEMA_VALIDATED])?;
            let database_value = this
                .get("documentDatabases")?
                .at(getDatabaseName(this, args![class_value])?)?;
            let expected_validator_json = r#"{
    "$jsonSchema": {
        "required": ["name"],
        "properties": {
            "name": {
                "bsonType": "string",
                "description": "must be a string and is required"
            }
        }
    },
    "$or": [
        { "phone": { "$type": "string" } },
        { "email": { "$regularExpression" : { "pattern": "@mongodb\\.com$", "options": "" } } },
        { "status": { "$in": [ "Unknown", "Incomplete" ] } }
    ]
}"#
            .to_value();
            let expected_validator =
                call_static(DOCUMENT, "fromJSON", args![expected_validator_json])?
                    .call("toPHP", &[])?;
            database_value.call("expects", args![mocks::once()])?.call("method", args!["command"])?.call("with", args![array! { "collMod" => class_value.get("collection")?, "validator" => expected_validator, "validationAction" => CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN, "validationLevel" => CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_MODERATE }, expected_write_options])?;
            this.get("schemaManager")?.call(
                "updateDocumentValidator",
                args![class_value.get("name")?, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testUpdateDocumentValidatorShouldThrowExceptionForMappedSuperclass() {
    run(
        &TEST,
        "testUpdateDocumentValidatorShouldThrowExceptionForMappedSuperclass",
        |this| {
            let class_value = this.dm().call("getClassMetadata", args![BASE_DOCUMENT])?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
                this.get("schemaManager")?
                    .call("updateDocumentValidator", args![class_value.get("name")?])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testUpdateDocumentValidatorReset() {
    run_with(
        &TEST,
        "testUpdateDocumentValidatorReset",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let class_value = this.dm().call("getClassMetadata", args![CMS_ARTICLE])?;
            let database_value = this
                .get("documentDatabases")?
                .at(getDatabaseName(this, args![class_value])?)?;
            database_value.call("expects", args![mocks::once()])?.call("method", args!["command"])?.call("with", args![array! { "collMod" => class_value.get("collection")?, "validator" => cast_object(array![]), "validationAction" => CLASS_METADATA_SCHEMA_VALIDATION_ACTION_ERROR, "validationLevel" => CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_STRICT }, expected_write_options])?;
            this.get("schemaManager")?.call(
                "updateDocumentValidator",
                args![class_value.get("name")?, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testCreateDocumentCollection() {
    run_with(
        &TEST,
        "testCreateDocumentCollection",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let cm = this.dm().call("getClassMetadata", args![CMS_ARTICLE])?;
            cm.set("collectionCapped", true)?;
            cm.set("collectionSize", 1_048_576)?;
            cm.set("collectionMax", 32)?;

            let options = array! { "capped" => true, "size" => 1_048_576, "max" => 32 };

            let database_value = this
                .get("documentDatabases")?
                .at(getDatabaseName(this, args![cm])?)?;
            database_value
                .call("expects", args![mocks::once()])?
                .call("method", args!["createCollection"])?
                .call(
                    "with",
                    args![
                        "CmsArticle",
                        writeOptions(
                            this,
                            args![ops::add(&options.clone(), &expected_write_options.clone())?]
                        )?
                    ],
                )?;

            this.get("schemaManager")?.call(
                "createDocumentCollection",
                args![CMS_ARTICLE, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testCreateDocumentCollectionForFile() {
    run_with(
        &TEST,
        "testCreateDocumentCollectionForFile",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let database_value = this.get("documentDatabases")?.at(getDatabaseName(
                this,
                args![this.dm().call("getClassMetadata", args![FILE])?],
            )?)?;
            database_value
                .call("expects", args![mocks::exactly(2)])?
                .call("method", args!["createCollection"])?
                .call(
                    "with",
                    args![
                        constraint("stringStartsWith", args!["fs."]),
                        writeOptions(this, args![expected_write_options])?
                    ],
                )?;

            this.get("schemaManager")?.call(
                "createDocumentCollection",
                args![FILE, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testCreateDocumentCollectionWithValidator() {
    run_with(
        &TEST,
        "testCreateDocumentCollectionWithValidator",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let expected_validator_json = r#"{
    "$jsonSchema": {
        "required": ["name"],
        "properties": {
            "name": {
                "bsonType": "string",
                "description": "must be a string and is required"
            }
        }
    },
    "$or": [
        { "phone": { "$type": "string" } },
        { "email": { "$regularExpression" : { "pattern": "@mongodb\\.com$", "options": "" } } },
        { "status": { "$in": [ "Unknown", "Incomplete" ] } }
    ]
}"#
            .to_value();
            let expected_validator =
                call_static(DOCUMENT, "fromJSON", args![expected_validator_json])?
                    .call("toPHP", &[])?;
            let options = array! { "capped" => false, "size" => Value::Null, "max" => Value::Null, "validator" => expected_validator, "validationAction" => CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN, "validationLevel" => CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_MODERATE };
            let cm = this
                .dm()
                .call("getClassMetadata", args![SCHEMA_VALIDATED])?;
            let database_value = this
                .get("documentDatabases")?
                .at(getDatabaseName(this, args![cm])?)?;
            database_value
                .call("expects", args![mocks::once()])?
                .call("method", args!["createCollection"])?
                .call(
                    "with",
                    args![
                        "SchemaValidated",
                        ops::add(&options.clone(), &expected_write_options.clone())?
                    ],
                )?;

            this.get("schemaManager")?.call(
                "createDocumentCollection",
                args![cm.get("name")?, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testCreateView() {
    run_with(&TEST, "testCreateView", &[getWriteOptions], |this, a| {
        let expected_write_options = param(a, 0);
        let max_time_ms = param(a, 1);
        let write_concern = param(a, 2);
        let cm = this.dm().call("getClassMetadata", args![USER_NAME])?;

        let options = array![];

        let database_value = this
            .get("documentDatabases")?
            .at(getDatabaseName(this, args![cm])?)?;
        database_value
            .call("expects", args![mocks::never()])?
            .call("method", args!["createCollection"])?;

        database_value.call("expects", args![mocks::once()])?.call("method", args!["command"])?.call("with", args![array! { "create" => "user-name", "viewOn" => "CmsUser", "pipeline" => array![array! { "$project" => array! { "username" => true } }] }, writeOptions(this, args![ops::add(&options.clone(), &expected_write_options.clone())?])?])?;

        let root_collection = this.get("documentCollections")?.at("CmsUser")?;
        root_collection
            .call("method", args!["getCollectionName"])?
            .call("willReturn", args!["CmsUser"])?;

        this.get("schemaManager")?.call(
            "createDocumentCollection",
            args![USER_NAME, max_time_ms, write_concern],
        )?;
        Ok(())
    });
}

#[test]
fn testCreateTimeSeriesCollection() {
    run_with(
        &TEST,
        "testCreateTimeSeriesCollection",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let metadata = this
                .dm()
                .call("getClassMetadata", args![TIME_SERIES_DOCUMENT])?;

            let options = array! { "timeseries" => array! { "timeField" => "time", "metaField" => "metadata", "granularity" => enum_case(GRANULARITY, "Seconds") }, "expireAfterSeconds" => 86_400 };

            let database_value = this
                .get("documentDatabases")?
                .at(getDatabaseName(this, args![metadata])?)?;
            database_value
                .call("expects", args![mocks::once()])?
                .call("method", args!["createCollection"])?
                .call(
                    "with",
                    args![
                        "TimeSeriesDocument",
                        writeOptions(
                            this,
                            args![ops::add(&options.clone(), &expected_write_options.clone())?]
                        )?
                    ],
                )?;

            this.get("schemaManager")?.call(
                "createDocumentCollection",
                args![TIME_SERIES_DOCUMENT, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testCreateCollections() {
    run_with(
        &TEST,
        "testCreateCollections",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let created_collections = Reference::default();
            let class_value = this.dm().call("getClassMetadata", args![TOURNAMENT])?;
            assert_same(
                CLASS_METADATA_INHERITANCE_TYPE_SINGLE_COLLECTION,
                class_value.get("inheritanceType")?,
            );

            created_collections.assign(array![]);
            for (_, database_value) in this.get("documentDatabases")?.each()? {
                database_value
                    .call("expects", args![mocks::at_least_once()])?
                    .call("method", args!["createCollection"])?
                    .call(
                        "with",
                        args![
                            constraint("anything", &[]),
                            writeOptions(this, args![expected_write_options])?
                        ],
                    )?
                    .call(
                        "willReturnCallback",
                        args![{
                            let created_collections = created_collections.clone();
                            closure(move |a| {
                                let collection_name = param(a, 0);
                                created_collections.write(&[Step::Push], &collection_name)?;
                                Ok(Value::Null)
                            })
                        }],
                    )?;

                database_value
                    .call("expects", args![mocks::at_least_once()])?
                    .call("method", args!["command"])?
                    .call(
                        "with",
                        args![
                            constraint("anything", &[]),
                            writeOptions(this, args![expected_write_options])?
                        ],
                    )?;
            }

            this.get("schemaManager")?
                .call("createCollections", args![max_time_ms, write_concern])?;
            assert_same(
                1,
                array_count_values(args![created_collections.value()])?.at("Tournament")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testDropCollections() {
    run_with(
        &TEST,
        "testDropCollections",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            for (_, collection) in this.get("documentCollections")?.each()? {
                collection
                    .call("expects", args![mocks::at_least_once()])?
                    .call("method", args!["drop"])?
                    .call(
                        "with",
                        args![writeOptions(this, args![expected_write_options])?],
                    )?;
            }

            this.get("schemaManager")?
                .call("dropCollections", args![max_time_ms, write_concern])?;
            Ok(())
        },
    );
}

#[test]
fn testDropDocumentCollection() {
    run_with(
        &TEST,
        "testDropDocumentCollection",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let cms_article_collection_name = this
                .dm()
                .call("getClassMetadata", args![CMS_ARTICLE])?
                .call("getCollection", &[])?;
            for (collection_name, collection) in this.get("documentCollections")?.each()? {
                if identical(&collection_name, &cms_article_collection_name) {
                    collection
                        .call("expects", args![mocks::once()])?
                        .call("method", args!["drop"])?
                        .call(
                            "with",
                            args![writeOptions(this, args![expected_write_options])?],
                        )?;
                } else {
                    collection
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["drop"])?;
                }
            }

            this.get("schemaManager")?.call(
                "dropDocumentCollection",
                args![CMS_ARTICLE, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testDropDocumentCollectionForGridFSFile() {
    run_with(
        &TEST,
        "testDropDocumentCollectionForGridFSFile",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            for (_, collection) in this.get("documentCollections")?.each()? {
                collection
                    .call("expects", args![mocks::never()])?
                    .call("method", args!["drop"])?;
            }

            let file_bucket_name = this
                .dm()
                .call("getClassMetadata", args![FILE])?
                .call("getBucketName", &[])?;
            for (bucket_name, bucket) in this.get("documentBuckets")?.each()? {
                let files_collection = bucket.call("getFilesCollection", &[])?;

                let chunks_collection = bucket.call("getChunksCollection", &[])?;

                if identical(&bucket_name, &file_bucket_name) {
                    files_collection
                        .call("expects", args![mocks::once()])?
                        .call("method", args!["drop"])?
                        .call(
                            "with",
                            args![writeOptions(this, args![expected_write_options])?],
                        )?;
                    chunks_collection
                        .call("expects", args![mocks::once()])?
                        .call("method", args!["drop"])?
                        .call(
                            "with",
                            args![writeOptions(this, args![expected_write_options])?],
                        )?;
                } else {
                    files_collection
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["drop"])?;
                    chunks_collection
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["drop"])?;
                }
            }

            this.get("schemaManager")?.call(
                "dropDocumentCollection",
                args![FILE, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testDropView() {
    run_with(&TEST, "testDropView", &[getWriteOptions], |this, a| {
        let expected_write_options = param(a, 0);
        let max_time_ms = param(a, 1);
        let write_concern = param(a, 2);
        let view_name = this
            .dm()
            .call("getClassMetadata", args![USER_NAME])?
            .call("getCollection", &[])?;
        for (collection_name, collection) in this.get("documentCollections")?.each()? {
            if identical(&collection_name, &view_name) {
                collection
                    .call("expects", args![mocks::once()])?
                    .call("method", args!["drop"])?
                    .call(
                        "with",
                        args![writeOptions(this, args![expected_write_options])?],
                    )?;
            } else {
                collection
                    .call("expects", args![mocks::never()])?
                    .call("method", args!["drop"])?;
            }
        }

        this.get("schemaManager")?.call(
            "dropDocumentCollection",
            args![USER_NAME, max_time_ms, write_concern],
        )?;
        Ok(())
    });
}

#[test]
fn testDropDocumentDatabase() {
    run_with(
        &TEST,
        "testDropDocumentDatabase",
        &[getWriteOptions],
        |this, a| {
            let expected_write_options = param(a, 0);
            let max_time_ms = param(a, 1);
            let write_concern = param(a, 2);
            let cms_article_database_name = getDatabaseName(
                this,
                args![this.dm().call("getClassMetadata", args![CMS_ARTICLE])?],
            )?;
            for (database_name, database_value) in this.get("documentDatabases")?.each()? {
                if identical(&database_name, &cms_article_database_name) {
                    database_value
                        .call("expects", args![mocks::once()])?
                        .call("method", args!["drop"])?
                        .call(
                            "with",
                            args![writeOptions(this, args![expected_write_options])?],
                        )?;
                } else {
                    database_value
                        .call("expects", args![mocks::never()])?
                        .call("method", args!["drop"])?;
                }
            }

            this.get("schemaManager")?.call(
                "dropDocumentDatabase",
                args![CMS_ARTICLE, max_time_ms, write_concern],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testDropDatabases() {
    run_with(&TEST, "testDropDatabases", &[getWriteOptions], |this, a| {
        let expected_write_options = param(a, 0);
        let max_time_ms = param(a, 1);
        let write_concern = param(a, 2);
        for (_, database_value) in this.get("documentDatabases")?.each()? {
            database_value
                .call("expects", args![mocks::at_least_once()])?
                .call("method", args!["drop"])?
                .call(
                    "with",
                    args![writeOptions(this, args![expected_write_options])?],
                )?;
        }

        this.get("schemaManager")?
            .call("dropDatabases", args![max_time_ms, write_concern])?;
        Ok(())
    });
}

#[test]
fn testIsMongoIndexEquivalentToDocumentIndex() {
    run_with(
        &TEST,
        "testIsMongoIndexEquivalentToDocumentIndex",
        &[dataIsMongoIndexEquivalentToDocumentIndex],
        |this, a| {
            let expected = param(a, 0);
            let mut mongo_index = param(a, 1);
            let mut document_index = param(a, 2);
            let default_mongo_index = array! { "key" => array! { "foo" => 1, "bar" => -1 } };
            let default_document_index =
                array! { "keys" => array! { "foo" => 1, "bar" => -1 }, "options" => array![] };

            mongo_index = ops::add(&mongo_index.clone(), &default_mongo_index.clone())?;
            document_index = ops::add(&document_index.clone(), &default_document_index.clone())?;

            assert_same(
                &expected,
                this.get("schemaManager")?.call(
                    "isMongoIndexEquivalentToDocumentIndex",
                    args![new(INDEX_INFO, args![mongo_index])?, document_index],
                )?,
            );
            Ok(())
        },
    );
}

fn dataIsMongoIndexEquivalentToDocumentIndex(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "keysSame" => array! { "expected" => true, "mongoIndex" => array! { "key" => array! { "foo" => 1 } }, "documentIndex" => array! { "keys" => array! { "foo" => 1 } } }, "keysSameButNumericTypesDiffer" => array! { "expected" => true, "mongoIndex" => array! { "key" => array! { "foo" => 1.0 } }, "documentIndex" => array! { "keys" => array! { "foo" => 1 } } }, "keysDiffer" => array! { "expected" => false, "mongoIndex" => array! { "key" => array! { "foo" => 1 } }, "documentIndex" => array! { "keys" => array! { "foo" => -1 } } }, "compoundIndexKeysSame" => array! { "expected" => true, "mongoIndex" => array! { "key" => array! { "foo" => 1, "baz" => 1 } }, "documentIndex" => array! { "keys" => array! { "foo" => 1, "baz" => 1 } } }, "compoundIndexKeysSameDifferentOrder" => array! { "expected" => false, "mongoIndex" => array! { "key" => array! { "foo" => 1, "baz" => 1 } }, "documentIndex" => array! { "keys" => array! { "baz" => 1, "foo" => 1 } } },
        // Sparse option
        "sparseOnlyInMongoIndex" => array! { "expected" => false, "mongoIndex" => array! { "sparse" => true }, "documentIndex" => array![] }, "sparseOnlyInDocumentIndex" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "sparse" => true } } }, "sparseInBothIndexes" => array! { "expected" => true, "mongoIndex" => array! { "sparse" => true }, "documentIndex" => array! { "options" => array! { "sparse" => true } } },
        // Unique option
        "uniqueOnlyInMongoIndex" => array! { "expected" => false, "mongoIndex" => array! { "unique" => true }, "documentIndex" => array![] }, "uniqueOnlyInDocumentIndex" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "unique" => true } } }, "uniqueInBothIndexes" => array! { "expected" => true, "mongoIndex" => array! { "unique" => true }, "documentIndex" => array! { "options" => array! { "unique" => true } } },
        // bits option
        "bitsOnlyInMongoIndex" => array! { "expected" => false, "mongoIndex" => array! { "bits" => 5 }, "documentIndex" => array![] }, "bitsOnlyInDocumentIndex" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "bits" => 5 } } }, "bitsInBothIndexesMismatch" => array! { "expected" => false, "mongoIndex" => array! { "bits" => 3 }, "documentIndex" => array! { "options" => array! { "bits" => 5 } } }, "bitsInBothIndexes" => array! { "expected" => true, "mongoIndex" => array! { "bits" => 5 }, "documentIndex" => array! { "options" => array! { "bits" => 5 } } },
        // max option
        "maxOnlyInMongoIndex" => array! { "expected" => false, "mongoIndex" => array! { "max" => 5 }, "documentIndex" => array![] }, "maxOnlyInDocumentIndex" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "max" => 5 } } }, "maxInBothIndexesMismatch" => array! { "expected" => false, "mongoIndex" => array! { "max" => 3 }, "documentIndex" => array! { "options" => array! { "max" => 5 } } }, "maxInBothIndexes" => array! { "expected" => true, "mongoIndex" => array! { "max" => 5 }, "documentIndex" => array! { "options" => array! { "max" => 5 } } },
        // min option
        "minOnlyInMongoIndex" => array! { "expected" => false, "mongoIndex" => array! { "min" => 5 }, "documentIndex" => array![] }, "minOnlyInDocumentIndex" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "min" => 5 } } }, "minInBothIndexesMismatch" => array! { "expected" => false, "mongoIndex" => array! { "min" => 3 }, "documentIndex" => array! { "options" => array! { "min" => 5 } } }, "minInBothIndexes" => array! { "expected" => true, "mongoIndex" => array! { "min" => 5 }, "documentIndex" => array! { "options" => array! { "min" => 5 } } },
        // partialFilterExpression
        "partialFilterExpressionOnlyInMongoIndex" => array! { "expected" => false, "mongoIndex" => array! { "partialFilterExpression" => array! { "foo" => 5 } }, "documentIndex" => array![] }, "partialFilterExpressionOnlyInDocumentIndex" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "partialFilterExpression" => array! { "foo" => 5 } } } }, "partialFilterExpressionOnlyInBothIndexesMismatch" => array! { "expected" => false, "mongoIndex" => array! { "partialFilterExpression" => array! { "foo" => 3 } }, "documentIndex" => array! { "options" => array! { "partialFilterExpression" => array! { "foo" => 5 } } } }, "partialFilterExpressionOnlyInBothIndexes" => array! { "expected" => true, "mongoIndex" => array! { "partialFilterExpression" => array! { "foo" => 5 } }, "documentIndex" => array! { "options" => array! { "partialFilterExpression" => array! { "foo" => 5 } } } }, "partialFilterExpressionEmptyInOneIndexIsSame" => array! { "expected" => true, "mongoIndex" => array! { "partialFilterExpression" => array![] }, "documentIndex" => array![] },
        // Comparing non-text Mongo index with text document index
        "textIndex" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "keys" => array! { "foo" => "text", "bar" => "text" } } },
        // geoHaystack index options
        "geoHaystackOptionsDifferent" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "bucketSize" => 16 } } },
        // index name autogenerated
        "indexNameAutogenerated" => array! { "expected" => true, "mongoIndex" => array! { "name" => "foo_1_bar_1" }, "documentIndex" => array![] },
        // background option
        "backgroundOptionOnlyInMongoIndex" => array! { "expected" => true, "mongoIndex" => array! { "background" => false }, "documentIndex" => array![] }, "backgroundOptionOnlyInDocumentIndex" => array! { "expected" => true, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "background" => false } } }, "backgroundOptionOnlyInBothIndexesMismatch" => array! { "expected" => true, "mongoIndex" => array! { "background" => false }, "documentIndex" => array! { "options" => array! { "background" => true } } }, "backgroundOptionOnlyInBothIndexesSame" => array! { "expected" => true, "mongoIndex" => array! { "background" => true }, "documentIndex" => array! { "options" => array! { "background" => true } } },
        // 2dsphereIndexVersion index options
        "2dsphereIndexVersionOptionsDifferent" => array! { "expected" => true, "mongoIndex" => array! { "2dsphereIndexVersion" => 3 }, "documentIndex" => array![] } },
    )
}

#[test]
fn testIsMongoIndexEquivalentToDocumentIndexWithTextIndexes() {
    run_with(
        &TEST,
        "testIsMongoIndexEquivalentToDocumentIndexWithTextIndexes",
        &[dataIsMongoTextIndexEquivalentToDocumentIndex],
        |this, a| {
            let expected = param(a, 0);
            let mut mongo_index = param(a, 1);
            let mut document_index = param(a, 2);
            let default_mongo_index = array! { "key" => array! { "_fts" => "text", "_ftsx" => 1 }, "weights" => array! { "bar" => 1, "foo" => 1 }, "default_language" => "english", "language_override" => "language", "textIndexVersion" => 3 };
            let default_document_index = array! { "keys" => array! { "foo" => "text", "bar" => "text" }, "options" => array![] };

            mongo_index = ops::add(&mongo_index.clone(), &default_mongo_index.clone())?;
            document_index = ops::add(&document_index.clone(), &default_document_index.clone())?;

            assert_same(
                &expected,
                this.get("schemaManager")?.call(
                    "isMongoIndexEquivalentToDocumentIndex",
                    args![new(INDEX_INFO, args![mongo_index])?, document_index],
                )?,
            );
            Ok(())
        },
    );
}

fn dataIsMongoTextIndexEquivalentToDocumentIndex(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "keysSame" => array! { "expected" => true, "mongoIndex" => array![], "documentIndex" => array! { "keys" => array! { "foo" => "text", "bar" => "text" } } }, "keysSameWithDifferentOrder" => array! { "expected" => true, "mongoIndex" => array![], "documentIndex" => array! { "keys" => array! { "bar" => "text", "foo" => "text" } } }, "keysDiffer" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "keys" => array! { "x" => "text", "y" => "text" } } }, "compoundIndexKeysSameAndWeightsSame" => array! { "expected" => true, "mongoIndex" => array! { "key" => array! { "a" => -1, "_fts" => "text", "_ftsx" => 1, "d" => 1 }, "weights" => array! { "b" => 1, "c" => 2 } }, "documentIndex" => array! { "keys" => array! { "a" => -1, "b" => "text", "c" => "text", "d" => 1 }, "options" => array! { "weights" => array! { "b" => 1, "c" => 2 } } } }, "compoundIndexKeysDifferentOrder" => array! { "expected" => false, "mongoIndex" => array! { "key" => array! { "_fts" => "text", "_ftsx" => 1, "a" => -1, "d" => 1 }, "weights" => array! { "b" => 1, "c" => 2 } }, "documentIndex" => array! { "keys" => array! { "a" => -1, "b" => "text", "c" => "text", "d" => 1 }, "options" => array! { "weights" => array! { "b" => 1, "c" => 2 } } } }, "compoundIndexKeysSameAndWeightsDiffer" => array! { "expected" => false, "mongoIndex" => array! { "key" => array! { "a" => -1, "_fts" => "text", "_ftsx" => 1, "d" => 1 }, "weights" => array! { "b" => 1, "c" => 2 } }, "documentIndex" => array! { "keys" => array! { "a" => -1, "b" => "text", "c" => "text", "d" => 1 }, "options" => array! { "weights" => array! { "b" => 3, "c" => 2 } } } }, "compoundIndexKeysDifferAndWeightsSame" => array! { "expected" => false, "mongoIndex" => array! { "key" => array! { "a" => 1, "_fts" => "text", "_ftsx" => 1, "d" => 1 }, "weights" => array! { "b" => 1, "c" => 2 } }, "documentIndex" => array! { "keys" => array! { "a" => -1, "b" => "text", "c" => "text", "d" => 1 }, "options" => array! { "weights" => array! { "b" => 1, "c" => 2 } } } }, "weightsSame" => array! { "expected" => true, "mongoIndex" => array! { "weights" => array! { "a" => 1, "b" => 2 } }, "documentIndex" => array! { "keys" => array! { "a" => "text", "b" => "text" }, "options" => array! { "weights" => array! { "a" => 1, "b" => 2 } } } }, "weightsSameAfterSorting" => array! { "expected" => true, "mongoIndex" => array! {
        // MongoDB returns the weights sorted by field name, but
        // simulate an unsorted response to test our own ksort().
        "weights" => array! { "a" => 1, "c" => 3, "b" => 2 } }, "documentIndex" => array! { "keys" => array! { "a" => "text", "b" => "text", "c" => "text" }, "options" => array! { "weights" => array! { "c" => 3, "a" => 1, "b" => 2 } } } }, "weightsSameButNumericTypesDiffer" => array! { "expected" => true, "mongoIndex" => array! { "weights" => array! { "a" => 1, "b" => 2 } }, "documentIndex" => array! { "keys" => array! { "a" => "text", "b" => "text" }, "options" => array! { "weights" => array! { "a" => 1.0, "b" => 2.0 } } } }, "defaultLanguageSame" => array! { "expected" => true, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "default_language" => "english" } } }, "defaultLanguageMismatch" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "default_language" => "german" } } }, "languageOverrideSame" => array! { "expected" => true, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "language_override" => "language" } } }, "languageOverrideMismatch" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "language_override" => "idioma" } } }, "textIndexVersionSame" => array! { "expected" => true, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "textIndexVersion" => 3 } } }, "textIndexVersionMismatch" => array! { "expected" => false, "mongoIndex" => array![], "documentIndex" => array! { "options" => array! { "textIndexVersion" => 2 } } } },
    )
}

fn getDatabaseName(this: &Case, a: &[Value]) -> R {
    let cm = param(a, 0);
    Ok({
        let value = {
            let value = cm.call("getDatabase", &[])?;
            if value.is_truthy() {
                value
            } else {
                this.dm()
                    .call("getConfiguration", &[])?
                    .call("getDefaultDB", &[])?
            }
        };
        if value.is_truthy() {
            value
        } else {
            "doctrine".to_value()
        }
    })
}

fn getMockBucket(this: &Case, _: &[Value]) -> R {
    let mock = mocks::create_mock(BUCKET);
    mock.call("method", args!["getFilesCollection"])?
        .call("willReturn", args![getMockCollection(this, &[])?])?;
    mock.call("method", args!["getChunksCollection"])?
        .call("willReturn", args![getMockCollection(this, &[])?])?;

    Ok(mock.clone())
}

fn getMockCollection(_: &Case, a: &[Value]) -> R {
    let name = param(a, 0);
    let collection = mocks::create_mock(COLLECTION);
    collection
        .call("method", args!["getCollectionName"])?
        .call(
            "willReturnCallback",
            args![{
                let name = name.clone();
                closure(move |_| Ok(name.clone()))
            }],
        )?;

    Ok(collection.clone())
}

fn getMockDatabase(this: &Case, _: &[Value]) -> R {
    let db = mocks::create_mock(DATABASE);
    db.call("method", args!["getCollection"])?.call(
        "willReturnCallback",
        args![{
            let this = this.clone();
            closure(move |a| {
                let collection = param(a, 0);
                let this = &this;
                this.get("documentCollections")?.at(&collection)
            })
        }],
    )?;
    db.call("method", args!["selectGridFSBucket"])?.call(
        "willReturnCallback",
        args![{
            let this = this.clone();
            closure(move |a| {
                let options = param(a, 0);
                let this = &this;
                this.get("documentBuckets")?.at(options.at("bucketName")?)
            })
        }],
    )?;
    db.call("method", args!["listCollections"])?.call(
        "willReturnCallback",
        args![{
            let this = this.clone();
            closure(move |_| {
                let this = &this;
                let mut collections = array![];
                for (collection_name, collection) in this.get("documentCollections")?.each()? {
                    collections.write(&[Step::Push], array! { "name" => collection_name })?;
                }

                createCollectionIterator(this, args![collections])
            })
        }],
    )?;

    Ok(db.clone())
}

fn writeOptions(_: &Case, a: &[Value]) -> R {
    let expected_write_options = param(a, 0);
    new(
        CALLBACK,
        args![{
            let expected_write_options = expected_write_options.clone();
            closure(move |a| {
                let value = param(a, 0);
                for (write_option, expected_value) in expected_write_options.each()? {
                    if !new(ARRAY_HAS_KEY, args![write_option])?
                        .call("evaluate", args![value, "", true])?
                        .is_truthy()
                    {
                        return Ok(Value::Bool(false));
                    }

                    if !new(IS_EQUAL, args![expected_value])?
                        .call("evaluate", args![value.at(&write_option)?, "", true])?
                        .is_truthy()
                    {
                        return Ok(Value::Bool(false));
                    }
                }

                Ok(Value::Bool(true))
            })
        }],
    )
}

fn createSearchIndexCommandException(_: &Case, _: &[Value]) -> R {
    new(
        COMMAND_EXCEPTION,
        args![
            "PlanExecutor error during aggregation :: caused by :: Search index commands are only supported with Atlas.",
            115
        ],
    )
}

fn createSearchNotEnabledCommandException(_: &Case, _: &[Value]) -> R {
    new(
        COMMAND_EXCEPTION,
        args![
            "Using Atlas Search Database Commands and the $listSearchIndexes aggregation stage requires additional configuration.",
            31_082
        ],
    )
}

fn createSearchIndexCommandExceptionForOlderServers(_: &Case, _: &[Value]) -> R {
    new(
        COMMAND_EXCEPTION,
        args![
            "Unrecognized pipeline stage name: '$listSearchIndexes'",
            40_324
        ],
    )
}

fn createIndexIterator(_: &Case, a: &[Value]) -> R {
    let indexes = param_or(a, 0, array![]);
    if interface_exists(args![INDEX_INFO_ITERATOR])?.is_truthy() {
        return new(
            INDEX_INFO_ITERATOR_ITERATOR,
            args![new(ARRAY_ITERATOR, args![indexes])?],
        );
    }

    new(
        ARRAY_ITERATOR,
        args![array_map(args![
            closure(|a| {
                let index_info = param(a, 0);
                new(INDEX_INFO, args![index_info])
            }),
            indexes
        ])?],
    )
}

fn createCollectionIterator(_: &Case, a: &[Value]) -> R {
    let collections = param_or(a, 0, array![]);
    if interface_exists(args![COLLECTION_INFO_ITERATOR])?.is_truthy() {
        return new(
            COLLECTION_INFO_COMMAND_ITERATOR,
            args![new(ARRAY_ITERATOR, args![collections])?],
        );
    }

    new(
        ARRAY_ITERATOR,
        args![array_map(args![
            closure(|a| {
                let collection_info = param(a, 0);
                new(COLLECTION_INFO, args![collection_info])
            }),
            collections
        ])?],
    )
}

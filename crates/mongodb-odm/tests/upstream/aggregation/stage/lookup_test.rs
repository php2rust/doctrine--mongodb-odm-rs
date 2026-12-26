//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/LookupTest.php

use crate::php::{test_case as base, *};

const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
const USER: &str = "Documents\\User";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const CMS_COMMENT: &str = "Documents\\CmsComment";
const REFERENCE_USER: &str = "Documents\\ReferenceUser";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\LookupTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    insertTestData(this, &[])?;
    Ok(Value::Null)
}

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder
            .call("lookup", args!["user"])?
            .call("alias", args!["user"])?;

        let expected_pipeline = array![
            array! { "$lookup" => array! { "from" => "users", "localField" => "userId", "foreignField" => "_id", "as" => "user" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

        assert_count(1, &result);
        assert_count(1, result.at(0)?.at("user")?);
        assert_same("alcaeus", result.at(0)?.at("user")?.at(0)?.at("username")?);
        Ok(())
    });
}

#[test]
fn testStageWithPipelineAsArray() {
    run(&TEST, "testStageWithPipelineAsArray", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder
            .call("lookup", args!["user"])?
            .call("excludeLocalAndForeignField", &[])?
            .call("alias", args!["user"])?
            .call("let", args![array! { "name" => "$username" }])?
            .call(
                "pipeline",
                args![array![
                    array! { "$match" => array! { "username" => "alcaeus" } },
                    array! { "$project" => array! { "_id" => 0, "username" => 1 } }
                ]],
            )?;

        let expected_pipeline = array![
            array! { "$lookup" => array! { "from" => "users", "as" => "user", "let" => array! { "name" => "$username" }, "pipeline" => array![array! { "$match" => array! { "username" => "alcaeus" } }, array! { "$project" => array! { "_id" => 0, "username" => 1 } }] } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testStageWithPipelineAsStage() {
    run(&TEST, "testStageWithPipelineAsStage", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        let lookup_pipeline_builder = this.dm().call("createAggregationBuilder", args![USER])?;
        builder
            .call("lookup", args!["user"])?
            .call("excludeLocalAndForeignField", &[])?
            .call("alias", args!["user"])?
            .call("let", args![array! { "name" => "$username" }])?
            .call(
                "pipeline",
                args![
                    lookup_pipeline_builder
                        .call("match", &[])?
                        .call("field", args!["username"])?
                        .call("equals", args!["alcaeus"])?
                        .call("project", &[])?
                        .call("includeFields", args![array!["username"]])?
                        .call("excludeFields", args![array!["_id"]])?
                ],
            )?;

        let expected_pipeline = array![
            array! { "$lookup" => array! { "from" => "users", "as" => "user", "let" => array! { "name" => "$username" }, "pipeline" => array![array! { "$match" => array! { "username" => "alcaeus" } }, array! { "$project" => array! { "_id" => 0, "username" => 1 } }] } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testThrowsExceptionUsingSameBuilderForPipeline() {
    run(
        &TEST,
        "testThrowsExceptionUsingSameBuilderForPipeline",
        |this| {
            let builder = this
                .dm()
                .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
                builder
                    .call("lookup", args!["user"])?
                    .call("excludeLocalAndForeignField", &[])?
                    .call("alias", args!["user"])?
                    .call("let", args![array! { "name" => "$username" }])?
                    .call(
                        "pipeline",
                        args![
                            builder
                                .call("match", &[])?
                                .call("field", args!["username"])?
                                .call("equals", args!["alcaeus"])?
                        ],
                    )?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testStageWithPipelineAndLocalForeignFields() {
    run(
        &TEST,
        "testStageWithPipelineAndLocalForeignFields",
        |this| {
            let builder = this
                .dm()
                .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
            let lookup_pipeline_builder =
                this.dm().call("createAggregationBuilder", args![USER])?;
            builder
                .call("lookup", args!["user"])?
                .call("alias", args!["user"])?
                .call("let", args![array! { "name" => "$username" }])?
                .call(
                    "pipeline",
                    args![
                        lookup_pipeline_builder
                            .call("match", &[])?
                            .call("field", args!["username"])?
                            .call("equals", args!["alcaeus"])?
                            .call("project", &[])?
                            .call("includeFields", args![array!["username"]])?
                            .call("excludeFields", args![array!["_id"]])?
                    ],
                )?;

            let expected_pipeline = array![
                array! { "$lookup" => array! { "from" => "users", "as" => "user", "localField" => "userId", "foreignField" => "_id", "let" => array! { "name" => "$username" }, "pipeline" => array![array! { "$match" => array! { "username" => "alcaeus" } }, array! { "$project" => array! { "_id" => 0, "username" => 1 } }] } }
            ];

            assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testStageWithFieldNameTranslation() {
    run(&TEST, "testStageWithFieldNameTranslation", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder
            .call("lookup", args![CMS_COMMENT])?
            .call("localField", args!["id"])?
            .call("foreignField", args!["authorIp"])?
            .call("alias", args!["user"])?;

        let expected_pipeline = array![
            array! { "$lookup" => array! { "from" => "CmsComment", "localField" => "_id", "foreignField" => "ip", "as" => "user" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testStageWithClassName() {
    run(&TEST, "testStageWithClassName", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder
            .call("lookup", args![USER])?
            .call("localField", args!["userId"])?
            .call("foreignField", args!["_id"])?
            .call("alias", args!["user"])?;

        let expected_pipeline = array![
            array! { "$lookup" => array! { "from" => "users", "localField" => "userId", "foreignField" => "_id", "as" => "user" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

        assert_count(1, &result);
        assert_count(1, result.at(0)?.at("user")?);
        assert_same("alcaeus", result.at(0)?.at("user")?.at(0)?.at("username")?);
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
            .call("lookup", args!["randomCollectionName"])?
            .call("localField", args!["userId"])?
            .call("foreignField", args!["_id"])?
            .call("alias", args!["user"])?;

        let expected_pipeline = array![
            array! { "$lookup" => array! { "from" => "randomCollectionName", "localField" => "userId", "foreignField" => "_id", "as" => "user" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

        assert_count(1, &result);
        assert_empty(result.at(0)?.at("user")?);
        Ok(())
    });
}

#[test]
fn testStageReferenceMany() {
    run(&TEST, "testStageReferenceMany", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![SIMPLE_REFERENCE_USER])?;
        builder
            .call("unwind", args!["$users"])?
            .call("lookup", args!["users"])?
            .call("alias", args!["users"])?;

        let expected_pipeline = array![
            array! { "$unwind" => "$users" },
            array! { "$lookup" => array! { "from" => "users", "localField" => "users", "foreignField" => "_id", "as" => "users" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

        assert_count(2, &result);
        assert_count(1, result.at(0)?.at("users")?);
        assert_same("alcaeus", result.at(0)?.at("users")?.at(0)?.at("username")?);
        assert_count(1, result.at(1)?.at("users")?);
        assert_same("malarzm", result.at(1)?.at("users")?.at(0)?.at("username")?);
        Ok(())
    });
}

#[test]
fn testStageReferenceManyStoreAsRef() {
    run(&TEST, "testStageReferenceManyStoreAsRef", |this| {
        let builder = this
            .dm()
            .call("createAggregationBuilder", args![REFERENCE_USER])?;
        builder
            .call("unwind", args!["$referencedUsers"])?
            .call("lookup", args!["referencedUsers"])?
            .call("alias", args!["users"])?;

        let expected_pipeline = array![
            array! { "$unwind" => "$referencedUsers" },
            array! { "$lookup" => array! { "from" => "users", "localField" => "referencedUsers.id", "foreignField" => "_id", "as" => "users" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

        assert_count(2, &result);
        assert_count(1, result.at(0)?.at("users")?);
        assert_same("alcaeus", result.at(0)?.at("users")?.at(0)?.at("username")?);
        assert_count(1, result.at(1)?.at("users")?);
        assert_same("malarzm", result.at(1)?.at("users")?.at(0)?.at("username")?);
        Ok(())
    });
}

#[test]
fn testStageReferenceOneInverse() {
    run(&TEST, "testStageReferenceOneInverse", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;
        builder
            .call("match", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["alcaeus"])?
            .call("lookup", args!["simpleReferenceOneInverse"])?
            .call("alias", args!["simpleReferenceOneInverse"])?;

        let expected_pipeline = array![
            array! { "$match" => array! { "username" => "alcaeus" } },
            array! { "$lookup" => array! { "from" => "SimpleReferenceUser", "localField" => "_id", "foreignField" => "userId", "as" => "simpleReferenceOneInverse" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

        assert_count(1, &result);
        assert_count(1, result.at(0)?.at("simpleReferenceOneInverse")?);
        Ok(())
    });
}

#[test]
fn testStageReferenceManyInverse() {
    run(&TEST, "testStageReferenceManyInverse", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;
        builder
            .call("match", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["alcaeus"])?
            .call("lookup", args!["simpleReferenceManyInverse"])?
            .call("alias", args!["simpleReferenceManyInverse"])?;

        let expected_pipeline = array![
            array! { "$match" => array! { "username" => "alcaeus" } },
            array! { "$lookup" => array! { "from" => "SimpleReferenceUser", "localField" => "_id", "foreignField" => "users", "as" => "simpleReferenceManyInverse" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

        assert_count(1, &result);
        assert_count(1, result.at(0)?.at("simpleReferenceManyInverse")?);
        Ok(())
    });
}

#[test]
fn testStageReferenceOneInverseStoreAsRef() {
    run(&TEST, "testStageReferenceOneInverseStoreAsRef", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;
        builder
            .call("match", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["alcaeus"])?
            .call("lookup", args!["embeddedReferenceOneInverse"])?
            .call("alias", args!["embeddedReferenceOneInverse"])?;

        let expected_pipeline = array![
            array! { "$match" => array! { "username" => "alcaeus" } },
            array! { "$lookup" => array! { "from" => "ReferenceUser", "localField" => "_id", "foreignField" => "referencedUser.id", "as" => "embeddedReferenceOneInverse" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

        assert_count(1, &result);
        assert_count(1, result.at(0)?.at("embeddedReferenceOneInverse")?);
        Ok(())
    });
}

#[test]
fn testStageReferenceManyInverseStoreAsRef() {
    run(&TEST, "testStageReferenceManyInverseStoreAsRef", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;
        builder
            .call("match", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["alcaeus"])?
            .call("lookup", args!["embeddedReferenceManyInverse"])?
            .call("alias", args!["embeddedReferenceManyInverse"])?;

        let expected_pipeline = array![
            array! { "$match" => array! { "username" => "alcaeus" } },
            array! { "$lookup" => array! { "from" => "ReferenceUser", "localField" => "_id", "foreignField" => "referencedUsers.id", "as" => "embeddedReferenceManyInverse" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

        assert_count(1, &result);
        assert_count(1, result.at(0)?.at("embeddedReferenceManyInverse")?);
        Ok(())
    });
}

fn insertTestData(this: &Case, _: &[Value]) -> R {
    // Creating collections before inserting data helps avoid aborted transactions on sharded clusters
    // Without this, the transaction fails because an "error from cluster data placement"
    let sm = this.dm().call("getSchemaManager", &[])?;
    sm.call("createDocumentCollection", args![USER])?;
    sm.call("createDocumentCollection", args![SIMPLE_REFERENCE_USER])?;
    sm.call("createDocumentCollection", args![REFERENCE_USER])?;

    let user1 = new(USER, &[])?;
    user1.call("setUsername", args!["alcaeus"])?;
    let user2 = new(USER, &[])?;
    user2.call("setUsername", args!["malarzm"])?;
    let user3 = new(USER, &[])?;
    user3.call("setUsername", args!["jmikola"])?;

    this.dm().call("persist", args![user1])?;
    this.dm().call("persist", args![user2])?;

    let simple_reference_user = new(SIMPLE_REFERENCE_USER, &[])?;
    simple_reference_user.set("user", &user1)?;
    simple_reference_user.call("addUser", args![user1])?;
    simple_reference_user.call("addUser", args![user2])?;

    let reference_user = new(REFERENCE_USER, &[])?;
    reference_user.call("setReferencedUser", args![user1])?;
    reference_user.call("addReferencedUser", args![user1])?;
    reference_user.call("addReferencedUser", args![user2])?;

    this.dm().call("persist", args![simple_reference_user])?;
    this.dm().call("persist", args![reference_user])?;
    this.dm().call("flush", &[])?;
    Ok(Value::Null)
}

#[test]
fn testStageAndDefaultAlias() {
    run(&TEST, "testStageAndDefaultAlias", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;
        builder.call("lookup", args!["simpleReferenceOneInverse"])?;

        let expected_pipeline = array![
            array! { "$lookup" => array! { "from" => "SimpleReferenceUser", "localField" => "_id", "foreignField" => "userId", "as" => "simpleReferenceOneInverse" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;
        assert_count(1, result.at(0)?.at("simpleReferenceOneInverse")?);
        Ok(())
    });
}

#[test]
fn testStageAndDefaultAliasOverride() {
    run(&TEST, "testStageAndDefaultAliasOverride", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;
        builder
            .call("lookup", args!["simpleReferenceOneInverse"])?
            .call("alias", args!["override"])?;

        let expected_pipeline = array![
            array! { "$lookup" => array! { "from" => "SimpleReferenceUser", "localField" => "_id", "foreignField" => "userId", "as" => "override" } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

        let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;
        assert_count(1, result.at(0)?.at("override")?);
        Ok(())
    });
}

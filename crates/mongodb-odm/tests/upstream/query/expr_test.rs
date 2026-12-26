//! Upstream: doctrine/mongodb-odm tests/Tests/Query/ExprTest.php

use crate::php::*;

const USER: &str = "Documents\\User";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const PROFILE: &str = "Documents\\Profile";
const DATE_TIME: &str = "DateTime";
const BAD_METHOD_CALL_EXCEPTION: &str = "BadMethodCallException";
const POINT: &str = "GeoJson\\Geometry\\Point";
const POLYGON: &str = "GeoJson\\Geometry\\Polygon";
const EXPR: &str = "Doctrine\\ODM\\MongoDB\\Query\\Expr";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Query\\ExprTest",
    ..TestClass::BASE
};

#[test]
fn testSelectIsPrepared() {
    run(&TEST, "testSelectIsPrepared", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("select", args!["id"])?;
        let query = qb.call("getQuery", &[])?;

        assert_equals(array! { "_id" => 1 }, query.call("debug", args!["select"])?);
        Ok(())
    });
}

#[test]
fn testInIsPrepared() {
    run(&TEST, "testInIsPrepared", |this| {
        let ids = array!["4f28aa84acee41388900000a"];

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["groups.id"])?
            .call("in", args![ids])?
            .call("select", args!["id"])?
            .call("hydrate", args![false])?;
        let query = qb.call("getQuery", &[])?;
        let debug = query.call("debug", args!["query"])?;

        assert_instance_of(OBJECT_ID, debug.at("groups.$id")?.at("$in")?.at(0)?);
        assert_equals(ids.at(0)?, text(&debug.at("groups.$id")?.at("$in")?.at(0)?));
        Ok(())
    });
}

#[test]
fn testAllIsPrepared() {
    run(&TEST, "testAllIsPrepared", |this| {
        let ids = array!["4f28aa84acee41388900000a"];

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["groups.id"])?
            .call("all", args![ids])?
            .call("select", args!["id"])?
            .call("hydrate", args![false])?;
        let query = qb.call("getQuery", &[])?;
        let debug = query.call("debug", args!["query"])?;

        assert_instance_of(OBJECT_ID, debug.at("groups.$id")?.at("$all")?.at(0)?);
        assert_equals(
            ids.at(0)?,
            text(&debug.at("groups.$id")?.at("$all")?.at(0)?),
        );
        Ok(())
    });
}

#[test]
fn testNotEqualIsPrepared() {
    run(&TEST, "testNotEqualIsPrepared", |this| {
        let id = "4f28aa84acee41388900000a".to_value();

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["groups.id"])?
            .call("notEqual", args![id])?
            .call("select", args!["id"])?
            .call("hydrate", args![false])?;
        let query = qb.call("getQuery", &[])?;
        let debug = query.call("debug", args!["query"])?;

        assert_instance_of(OBJECT_ID, debug.at("groups.$id")?.at("$ne")?);
        assert_equals(&id, text(&debug.at("groups.$id")?.at("$ne")?));
        Ok(())
    });
}

#[test]
fn testNotInIsPrepared() {
    run(&TEST, "testNotInIsPrepared", |this| {
        let ids = array!["4f28aa84acee41388900000a"];

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["groups.id"])?
            .call("notIn", args![ids])?
            .call("select", args!["id"])?
            .call("hydrate", args![false])?;
        let query = qb.call("getQuery", &[])?;
        let debug = query.call("debug", args!["query"])?;

        assert_instance_of(OBJECT_ID, debug.at("groups.$id")?.at("$nin")?.at(0)?);
        assert_equals(
            ids.at(0)?,
            text(&debug.at("groups.$id")?.at("$nin")?.at(0)?),
        );
        Ok(())
    });
}

#[test]
fn testAndIsPrepared() {
    run(&TEST, "testAndIsPrepared", |this| {
        let ids = array!["4f28aa84acee41388900000a"];

        let qb = this.dm().call("createQueryBuilder", args![USER])?;
        qb.call(
            "addAnd",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["groups.id"])?
                    .call("in", args![ids])?
            ],
        )?
        .call("select", args!["id"])?
        .call("hydrate", args![false])?;
        let query = qb.call("getQuery", &[])?;
        let debug = query.call("debug", args!["query"])?;

        assert_instance_of(
            OBJECT_ID,
            debug
                .at("$and")?
                .at(0)?
                .at("groups.$id")?
                .at("$in")?
                .at(0)?,
        );
        assert_equals(
            ids.at(0)?,
            text(
                &debug
                    .at("$and")?
                    .at(0)?
                    .at("groups.$id")?
                    .at("$in")?
                    .at(0)?,
            ),
        );
        Ok(())
    });
}

#[test]
fn testOrIsPrepared() {
    run(&TEST, "testOrIsPrepared", |this| {
        let ids = array!["4f28aa84acee41388900000a"];

        let qb = this.dm().call("createQueryBuilder", args![USER])?;
        qb.call(
            "addOr",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["groups.id"])?
                    .call("in", args![ids])?
            ],
        )?
        .call("select", args!["id"])?
        .call("hydrate", args![false])?;
        let query = qb.call("getQuery", &[])?;
        let debug = query.call("debug", args!["query"])?;

        assert_instance_of(
            OBJECT_ID,
            debug.at("$or")?.at(0)?.at("groups.$id")?.at("$in")?.at(0)?,
        );
        assert_equals(
            ids.at(0)?,
            text(&debug.at("$or")?.at(0)?.at("groups.$id")?.at("$in")?.at(0)?),
        );
        Ok(())
    });
}

#[test]
fn testMultipleQueryOperatorsArePrepared() {
    run(&TEST, "testMultipleQueryOperatorsArePrepared", |this| {
        let all = array!["4f28aa84acee41388900000a"];
        let in_value = array!["4f28aa84acee41388900000b"];
        let ne = "4f28aa84acee41388900000c".to_value();
        let nin = array!["4f28aa84acee41388900000d"];

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["groups.id"])?
            .call("all", args![all])?
            .call("field", args!["groups.id"])?
            .call("in", args![in_value])?
            .call("field", args!["groups.id"])?
            .call("notEqual", args![ne])?
            .call("field", args!["groups.id"])?
            .call("notIn", args![nin])?
            .call("select", args!["id"])?
            .call("hydrate", args![false])?;
        let query = qb.call("getQuery", &[])?;
        let debug = query.call("debug", args!["query"])?;

        assert_instance_of(OBJECT_ID, debug.at("groups.$id")?.at("$all")?.at(0)?);
        assert_equals(
            all.at(0)?,
            text(&debug.at("groups.$id")?.at("$all")?.at(0)?),
        );
        assert_instance_of(OBJECT_ID, debug.at("groups.$id")?.at("$in")?.at(0)?);
        assert_equals(
            in_value.at(0)?,
            text(&debug.at("groups.$id")?.at("$in")?.at(0)?),
        );
        assert_instance_of(OBJECT_ID, debug.at("groups.$id")?.at("$ne")?);
        assert_equals(&ne, text(&debug.at("groups.$id")?.at("$ne")?));
        assert_instance_of(OBJECT_ID, debug.at("groups.$id")?.at("$nin")?.at(0)?);
        assert_equals(
            nin.at(0)?,
            text(&debug.at("groups.$id")?.at("$nin")?.at(0)?),
        );
        Ok(())
    });
}

#[test]
fn testPrepareNestedDocuments() {
    run(&TEST, "testPrepareNestedDocuments", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call(
                "field",
                args!["address.subAddress.subAddress.subAddress.test"],
            )?
            .call("equals", args!["test"])?;
        let query = qb.call("getQuery", &[])?;
        let debug = query.call("debug", args!["query"])?;
        assert_equals(
            array! { "address.subAddress.subAddress.subAddress.testFieldName" => "test" },
            &debug,
        );
        Ok(())
    });
}

#[test]
fn testPreparePositionalOperator() {
    run(&TEST, "testPreparePositionalOperator", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateOne", &[])?
            .call("field", args!["phonenumbers.$.phonenumber"])?
            .call("equals", args!["foo"])?
            .call("field", args!["phonenumbers.$"])?
            .call("set", args![array! { "phonenumber" => "bar" }])?;

        assert_equals(
            array! { "phonenumbers.$.phonenumber" => "foo" },
            qb.call("getQueryArray", &[])?,
        );
        assert_equals(
            array! { "$set" => array! { "phonenumbers.$" => array! { "phonenumber" => "bar" } } },
            qb.call("getNewObj", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testSortIsPrepared() {
    run(&TEST, "testSortIsPrepared", |this| {
        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("sort", args!["id", "desc"])?;
        let mut query = qb.call("getQuery", &[])?;
        query = query.call("getQuery", &[])?;
        assert_equals(array! { "_id" => -1 }, query.at("sort")?);

        qb = this.dm().call("createQueryBuilder", args![USER])?.call(
            "sort",
            args!["address.subAddress.subAddress.subAddress.test", "asc"],
        )?;
        query = qb.call("getQuery", &[])?;
        query = query.call("getQuery", &[])?;
        assert_equals(
            array! { "address.subAddress.subAddress.subAddress.testFieldName" => 1 },
            query.at("sort")?,
        );
        Ok(())
    });
}

#[test]
fn testNestedWithOperator() {
    run(&TEST, "testNestedWithOperator", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call(
                "field",
                args!["address.subAddress.subAddress.subAddress.test"],
            )?
            .call("notIn", args![array!["test"]])?;
        let mut query = qb.call("getQuery", &[])?;
        query = query.call("getQuery", &[])?;
        assert_equals(
            array! { "address.subAddress.subAddress.subAddress.testFieldName" => array! { "$nin" => array!["test"] } },
            query.at("query")?,
        );
        Ok(())
    });
}

#[test]
fn testNewObjectIsPrepared() {
    run(&TEST, "testNewObjectIsPrepared", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateOne", &[])?
            .call(
                "field",
                args!["address.subAddress.subAddress.subAddress.test"],
            )?
            .call("popFirst", &[])?;
        let mut query = qb.call("getQuery", &[])?;
        query = query.call("getQuery", &[])?;
        assert_equals(
            array! { "$pop" => array! { "address.subAddress.subAddress.subAddress.testFieldName" => -1 } },
            query.at("newObj")?,
        );
        Ok(())
    });
}

#[test]
fn testReferencesUsesMinimalKeys() {
    run(&TEST, "testReferencesUsesMinimalKeys", |this| {
        let profile = new(PROFILE, &[])?;
        profile.call("setProfileId", args![new(OBJECT_ID, &[])?])?;
        this.dm().call("persist", args![profile])?;

        let expr = createExpr(this, &[])?;
        expr.call("field", args!["profile"])?
            .call("references", args![profile])?;

        assert_equals(
            array! { "profile.$id" => profile.call("getProfileId", &[])? },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testReferencesUsesAllKeys() {
    run(&TEST, "testReferencesUsesAllKeys", |this| {
        let profile = new(PROFILE, &[])?;
        profile.call("setProfileId", args![new(OBJECT_ID, &[])?])?;
        this.dm().call("persist", args![profile])?;

        let expr = createExpr(this, &[])?;
        expr.call("field", args!["referenceToAnything"])?
            .call("references", args![profile])?;

        assert_equals(
            array! { "referenceToAnything.$id" => profile.call("getProfileId", &[])?, "referenceToAnything.$db" => "doctrine_odm_tests", "referenceToAnything.$ref" => "Profile" },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testReferencesUsesSomeKeys() {
    run(&TEST, "testReferencesUsesSomeKeys", |this| {
        let profile = new(PROFILE, &[])?;
        profile.call("setProfileId", args![new(OBJECT_ID, &[])?])?;
        this.dm().call("persist", args![profile])?;

        let expr = createExpr(this, &[])?;
        expr.call("field", args!["referenceToAnythingWithoutDb"])?
            .call("references", args![profile])?;

        assert_equals(
            array! { "referenceToAnythingWithoutDb.$id" => profile.call("getProfileId", &[])?, "referenceToAnythingWithoutDb.$ref" => "Profile" },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testReferencesAndAdditionalSearch() {
    run(&TEST, "testReferencesAndAdditionalSearch", |this| {
        let profile = new(PROFILE, &[])?;
        profile.call("setProfileId", args![new(OBJECT_ID, &[])?])?;
        this.dm().call("persist", args![profile])?;

        let now = new(DATE_TIME, &[])?;
        let qb = this.dm().call("createQueryBuilder", args![USER])?;
        qb.call("field", args!["profile"])?
            .call("equals", args![profile])?;
        qb.call(
            "addOr",
            args![
                qb.call("expr", &[])?
                    .call("field", args!["deletedAt"])?
                    .call("equals", args![Value::Null])?,
                qb.call("expr", &[])?
                    .call("field", args!["deletedAt"])?
                    .call("gte", args![now.call("getTimestamp", &[])?])?
            ],
        )?;

        assert_equals(
            array! { "profile.$id" => profile.call("getProfileId", &[])?, "profile.$ref" => "Profile", "$or" => array![array! { "deletedAt" => Value::Null }, array! { "deletedAt" => array! { "$gte" => now.call("getTimestamp", &[])? } }] },
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

#[test]
fn testAddToSetWithValue() {
    run(&TEST, "testAddToSetWithValue", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("field", args!["a"])?.call("addToSet", args![1])?,
        );
        assert_equals(
            array! { "$addToSet" => array! { "a" => 1 } },
            expr.call("getNewObj", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testAddToSetWithExpression() {
    run(&TEST, "testAddToSetWithExpression", |this| {
        let expr = createExpr(this, &[])?;
        let each_expr = createExpr(this, &[])?;
        each_expr.call("each", args![array![1, 2]])?;

        assert_same(
            &expr,
            expr.call("field", args!["a"])?
                .call("addToSet", args![each_expr])?,
        );
        assert_equals(
            array! { "$addToSet" => array! { "a" => array! { "$each" => array![1, 2] } } },
            expr.call("getNewObj", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testLanguageWithText() {
    run(&TEST, "testLanguageWithText", |this| {
        let expr = createExpr(this, &[])?;
        expr.call("text", args!["foo"])?;

        assert_same(&expr, expr.call("language", args!["en"])?);
        assert_equals(
            array! { "$text" => array! { "$search" => "foo", "$language" => "en" } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testLanguageRequiresTextOperator() {
    run(&TEST, "testLanguageRequiresTextOperator", |this| {
        let expr = createExpr(this, &[])?;
        expect_exception(BAD_METHOD_CALL_EXCEPTION).thrown_by(|| {
            expr.call("language", args!["en"])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testCaseSensitiveWithText() {
    run(&TEST, "testCaseSensitiveWithText", |this| {
        let expr = createExpr(this, &[])?;
        expr.call("text", args!["foo"])?;

        assert_same(&expr, expr.call("caseSensitive", args![true])?);
        assert_equals(
            array! { "$text" => array! { "$search" => "foo", "$caseSensitive" => true } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testCaseSensitiveFalseRemovesOption() {
    run(&TEST, "testCaseSensitiveFalseRemovesOption", |this| {
        let expr = createExpr(this, &[])?;
        expr.call("text", args!["foo"])?;

        expr.call("caseSensitive", args![true])?;
        expr.call("caseSensitive", args![false])?;
        assert_equals(
            array! { "$text" => array! { "$search" => "foo" } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testCaseSensitiveRequiresTextOperator() {
    run(&TEST, "testCaseSensitiveRequiresTextOperator", |this| {
        let expr = createExpr(this, &[])?;
        expect_exception(BAD_METHOD_CALL_EXCEPTION).thrown_by(|| {
            expr.call("caseSensitive", args![false])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testDiacriticSensitiveWithText() {
    run(&TEST, "testDiacriticSensitiveWithText", |this| {
        let expr = createExpr(this, &[])?;
        expr.call("text", args!["foo"])?;

        assert_same(&expr, expr.call("diacriticSensitive", args![true])?);
        assert_equals(
            array! { "$text" => array! { "$search" => "foo", "$diacriticSensitive" => true } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testDiacriticSensitiveFalseRemovesOption() {
    run(&TEST, "testDiacriticSensitiveFalseRemovesOption", |this| {
        let expr = createExpr(this, &[])?;
        expr.call("text", args!["foo"])?;

        expr.call("diacriticSensitive", args![true])?;
        expr.call("diacriticSensitive", args![false])?;
        assert_equals(
            array! { "$text" => array! { "$search" => "foo" } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testDiacriticSensitiveRequiresTextOperator() {
    run(
        &TEST,
        "testDiacriticSensitiveRequiresTextOperator",
        |this| {
            let expr = createExpr(this, &[])?;
            expect_exception(BAD_METHOD_CALL_EXCEPTION).thrown_by(|| {
                expr.call("diacriticSensitive", args![false])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testOperatorWithCurrentField() {
    run(&TEST, "testOperatorWithCurrentField", |this| {
        let expr = createExpr(this, &[])?;
        expr.call("field", args!["field"])?;

        assert_same(&expr, expr.call("operator", args!["$op", "value"])?);
        assert_equals(
            array! { "field" => array! { "$op" => "value" } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testOperatorWithCurrentFieldWrapsEqualityCriteria() {
    run(
        &TEST,
        "testOperatorWithCurrentFieldWrapsEqualityCriteria",
        |this| {
            let expr = createExpr(this, &[])?;

            assert_same(
                &expr,
                expr.call("field", args!["a"])?.call("equals", args![1])?,
            );
            assert_same(&expr, expr.call("field", args!["a"])?.call("lt", args![2])?);
            assert_same(
                &expr,
                expr.call("field", args!["b"])?
                    .call("equals", args![Value::Null])?,
            );
            assert_same(&expr, expr.call("field", args!["b"])?.call("lt", args![2])?);
            assert_same(
                &expr,
                expr.call("field", args!["c"])?
                    .call("equals", args![array![]])?,
            );
            assert_same(&expr, expr.call("field", args!["c"])?.call("lt", args![2])?);
            assert_same(
                &expr,
                expr.call("field", args!["d"])?
                    .call("equals", args![array! { "x" => 1 }])?,
            );
            assert_same(&expr, expr.call("field", args!["d"])?.call("lt", args![2])?);

            let expected_query = array! { "a" => array! { "$in" => array![1], "$lt" => 2 }, "b" => array! { "$in" => array![Value::Null], "$lt" => 2 },
            // Equality match on empty array cannot be distinguished from no criteria and will be overridden
            "c" => array! { "$lt" => 2 }, "d" => array! { "$in" => array![array! { "x" => 1 }], "$lt" => 2 } };

            assert_equals(&expected_query, expr.call("getQuery", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testOperatorWithoutCurrentField() {
    run(&TEST, "testOperatorWithoutCurrentField", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(&expr, expr.call("operator", args!["$op", "value"])?);
        assert_equals(array! { "$op" => "value" }, expr.call("getQuery", &[])?);
        Ok(())
    });
}

#[test]
fn testOperatorWithoutCurrentFieldWrapsEqualityCriteria() {
    run(
        &TEST,
        "testOperatorWithoutCurrentFieldWrapsEqualityCriteria",
        |this| {
            let mut expr = createExpr(this, &[])?;
            assert_same(&expr, expr.call("equals", args![1])?);
            assert_same(&expr, expr.call("lt", args![2])?);
            assert_equals(
                array! { "$in" => array![1], "$lt" => 2 },
                expr.call("getQuery", &[])?,
            );

            expr = createExpr(this, &[])?;
            assert_same(&expr, expr.call("equals", args![Value::Null])?);
            assert_same(&expr, expr.call("lt", args![2])?);
            assert_equals(
                array! { "$in" => array![Value::Null], "$lt" => 2 },
                expr.call("getQuery", &[])?,
            );

            expr = createExpr(this, &[])?;
            assert_same(&expr, expr.call("equals", args![array![]])?);
            assert_same(&expr, expr.call("lt", args![2])?);

            // Equality match on empty array cannot be distinguished from no criteria and will be overridden
            assert_equals(array! { "$lt" => 2 }, expr.call("getQuery", &[])?);

            expr = createExpr(this, &[])?;
            assert_same(&expr, expr.call("equals", args![array! { "x" => 1 }])?);
            assert_same(&expr, expr.call("lt", args![2])?);
            assert_equals(
                array! { "$in" => array![array! { "x" => 1 }], "$lt" => 2 },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

fn provideGeoJsonPoint(_: &Case, _: &[Value]) -> R {
    let coordinates = array![1, 2];
    let json = array! { "type" => "Point", "coordinates" => coordinates };
    let expected = array! { "$geometry" => json };

    Ok(
        array! { "array" => array![json, expected], "object" => array![new(POINT, args![coordinates])?, expected] },
    )
}

#[test]
fn testNearWithGeoJsonPoint() {
    run_with(
        &TEST,
        "testNearWithGeoJsonPoint",
        &[provideGeoJsonPoint],
        |this, a| {
            let point = param(a, 0);
            let expected = param(a, 1);
            let expr = createExpr(this, &[])?;

            assert_same(&expr, expr.call("near", args![point])?);
            assert_equals(array! { "$near" => expected }, expr.call("getQuery", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testNearWithGeoJsonPointAndMinDistance() {
    run(&TEST, "testNearWithGeoJsonPointAndMinDistance", |this| {
        let expr = createExpr(this, &[])?;

        let coordinates = array![1, 2];
        let point = new(POINT, args![coordinates])?;

        assert_same(&expr, expr.call("near", args![point, Value::Null, 5])?);
        assert_equals(
            array! { "$near" => array! { "$geometry" => array! { "type" => "Point", "coordinates" => coordinates }, "$minDistance" => 5 } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testNearWithGeoJsonPointAndMaxDistance() {
    run(&TEST, "testNearWithGeoJsonPointAndMaxDistance", |this| {
        let expr = createExpr(this, &[])?;

        let coordinates = array![1, 2];
        let point = new(POINT, args![coordinates])?;

        assert_same(
            &expr,
            expr.call("near", args![point, Value::Null, Value::Null, 10])?,
        );
        assert_equals(
            array! { "$near" => array! { "$geometry" => array! { "type" => "Point", "coordinates" => coordinates }, "$maxDistance" => 10 } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testNearWithGeoJsonPointAndMinAndMaxDistance() {
    run(
        &TEST,
        "testNearWithGeoJsonPointAndMinAndMaxDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            let coordinates = array![1, 2];
            let point = new(POINT, args![coordinates])?;

            assert_same(&expr, expr.call("near", args![point, Value::Null, 5, 10])?);
            assert_equals(
                array! { "$near" => array! { "$geometry" => array! { "type" => "Point", "coordinates" => coordinates }, "$minDistance" => 5, "$maxDistance" => 10 } },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearWithLegacyCoordinates() {
    run(&TEST, "testNearWithLegacyCoordinates", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(&expr, expr.call("near", args![1, 2])?);
        assert_equals(
            array! { "$near" => array![1, 2] },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testNearWithLegacyCoordinatesAndMinDistance() {
    run(
        &TEST,
        "testNearWithLegacyCoordinatesAndMinDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            assert_same(&expr, expr.call("near", args![1, 2, 5])?);
            assert_equals(
                array! { "$near" => array![1, 2], "$minDistance" => 5 },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearWithLegacyCoordinatesAndMaxDistance() {
    run(
        &TEST,
        "testNearWithLegacyCoordinatesAndMaxDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            assert_same(&expr, expr.call("near", args![1, 2, Value::Null, 10])?);
            assert_equals(
                array! { "$near" => array![1, 2], "$maxDistance" => 10 },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearWithLegacyCoordinatesAndMinAndMaxDistance() {
    run(
        &TEST,
        "testNearWithLegacyCoordinatesAndMinAndMaxDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            assert_same(&expr, expr.call("near", args![1, 2, 5, 10])?);
            assert_equals(
                array! { "$near" => array![1, 2], "$minDistance" => 5, "$maxDistance" => 10 },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearSphereWithGeoJsonPoint() {
    run_with(
        &TEST,
        "testNearSphereWithGeoJsonPoint",
        &[provideGeoJsonPoint],
        |this, a| {
            let point = param(a, 0);
            let expected = param(a, 1);
            let expr = createExpr(this, &[])?;

            assert_same(&expr, expr.call("nearSphere", args![point])?);
            assert_equals(
                array! { "$nearSphere" => expected },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearSphereWithGeoJsonPointAndMinDistance() {
    run(
        &TEST,
        "testNearSphereWithGeoJsonPointAndMinDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            let coordinates = array![1, 2];
            let point = new(POINT, args![coordinates])?;

            assert_same(
                &expr,
                expr.call("nearSphere", args![point, Value::Null, 5])?,
            );
            assert_equals(
                array! { "$nearSphere" => array! { "$geometry" => array! { "type" => "Point", "coordinates" => coordinates }, "$minDistance" => 5 } },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearSphereWithGeoJsonPointAndMaxDistance() {
    run(
        &TEST,
        "testNearSphereWithGeoJsonPointAndMaxDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            let coordinates = array![1, 2];
            let point = new(POINT, args![coordinates])?;

            assert_same(
                &expr,
                expr.call("nearSphere", args![point, Value::Null, Value::Null, 10])?,
            );
            assert_equals(
                array! { "$nearSphere" => array! { "$geometry" => array! { "type" => "Point", "coordinates" => coordinates }, "$maxDistance" => 10 } },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearSphereWithGeoJsonPointAndMinAndMaxDistance() {
    run(
        &TEST,
        "testNearSphereWithGeoJsonPointAndMinAndMaxDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            let coordinates = array![1, 2];
            let point = new(POINT, args![coordinates])?;

            assert_same(
                &expr,
                expr.call("nearSphere", args![point, Value::Null, 5, 10])?,
            );
            assert_equals(
                array! { "$nearSphere" => array! { "$geometry" => array! { "type" => "Point", "coordinates" => coordinates }, "$minDistance" => 5, "$maxDistance" => 10 } },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearSphereWithLegacyCoordinates() {
    run(&TEST, "testNearSphereWithLegacyCoordinates", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(&expr, expr.call("nearSphere", args![1, 2])?);
        assert_equals(
            array! { "$nearSphere" => array![1, 2] },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testNearSphereWithLegacyCoordinatesAndMinDistance() {
    run(
        &TEST,
        "testNearSphereWithLegacyCoordinatesAndMinDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            assert_same(&expr, expr.call("nearSphere", args![1, 2, 5])?);
            assert_equals(
                array! { "$nearSphere" => array![1, 2], "$minDistance" => 5 },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearSphereWithLegacyCoordinatesAndMaxDistance() {
    run(
        &TEST,
        "testNearSphereWithLegacyCoordinatesAndMaxDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            assert_same(
                &expr,
                expr.call("nearSphere", args![1, 2, Value::Null, 10])?,
            );
            assert_equals(
                array! { "$nearSphere" => array![1, 2], "$maxDistance" => 10 },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testNearSphereWithLegacyCoordinatesAndMinAndMaxDistance() {
    run(
        &TEST,
        "testNearSphereWithLegacyCoordinatesAndMinAndMaxDistance",
        |this| {
            let expr = createExpr(this, &[])?;

            assert_same(&expr, expr.call("nearSphere", args![1, 2, 5, 10])?);
            assert_equals(
                array! { "$nearSphere" => array![1, 2], "$minDistance" => 5, "$maxDistance" => 10 },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testPullWithValue() {
    run(&TEST, "testPullWithValue", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("field", args!["a"])?.call("pull", args![1])?,
        );
        assert_equals(
            array! { "$pull" => array! { "a" => 1 } },
            expr.call("getNewObj", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testPullWithExpression() {
    run(&TEST, "testPullWithExpression", |this| {
        let expr = createExpr(this, &[])?;
        let nested_expr = createExpr(this, &[])?;
        nested_expr.call("gt", args![3])?;

        assert_same(
            &expr,
            expr.call("field", args!["a"])?
                .call("pull", args![nested_expr])?,
        );
        assert_equals(
            array! { "$pull" => array! { "a" => array! { "$gt" => 3 } } },
            expr.call("getNewObj", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testPushWithValue() {
    run(&TEST, "testPushWithValue", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("field", args!["a"])?.call("push", args![1])?,
        );
        assert_equals(
            array! { "$push" => array! { "a" => 1 } },
            expr.call("getNewObj", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testPushWithExpression() {
    run(&TEST, "testPushWithExpression", |this| {
        let expr = createExpr(this, &[])?;
        let inner_expr = createExpr(this, &[])?;
        inner_expr
            .call(
                "each",
                args![array![array! { "x" => 1 }, array! { "x" => 2 }]],
            )?
            .call("slice", args![-2])?
            .call("sort", args!["x", 1])?;

        let expected_new_obj = array! { "$push" => array! { "a" => array! { "$each" => array![array! { "x" => 1 }, array! { "x" => 2 }], "$slice" => -2, "$sort" => array! { "x" => 1 } } } };

        assert_same(
            &expr,
            expr.call("field", args!["a"])?
                .call("push", args![inner_expr])?,
        );
        assert_equals(&expected_new_obj, expr.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testPushWithExpressionShouldEnsureEachOperatorAppearsFirst() {
    run(
        &TEST,
        "testPushWithExpressionShouldEnsureEachOperatorAppearsFirst",
        |this| {
            let expr = createExpr(this, &[])?;
            let inner_expr = createExpr(this, &[])?;
            inner_expr
                .call("sort", args!["x", 1])?
                .call("slice", args![-2])?
                .call(
                    "each",
                    args![array![array! { "x" => 1 }, array! { "x" => 2 }]],
                )?;

            let expected_new_obj = array! { "$push" => array! { "a" => array! { "$each" => array![array! { "x" => 1 }, array! { "x" => 2 }], "$sort" => array! { "x" => 1 }, "$slice" => -2 } } };

            assert_same(
                &expr,
                expr.call("field", args!["a"])?
                    .call("push", args![inner_expr])?,
            );
            assert_same(&expected_new_obj, expr.call("getNewObj", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testPushWithPosition() {
    run(&TEST, "testPushWithPosition", |this| {
        let expr = createExpr(this, &[])?;
        let inner_expr = createExpr(this, &[])?;
        inner_expr
            .call("each", args![array![20, 30]])?
            .call("position", args![0])?;

        let expected_new_obj = array! { "$push" => array! { "a" => array! { "$each" => array![20, 30], "$position" => 0 } } };

        assert_same(
            &expr,
            expr.call("field", args!["a"])?
                .call("push", args![inner_expr])?,
        );
        assert_equals(&expected_new_obj, expr.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testGeoIntersects() {
    run_with(
        &TEST,
        "testGeoIntersects",
        &[provideGeoJsonPolygon],
        |this, a| {
            let geometry = param(a, 0);
            let expected = param(a, 1);
            let expr = createExpr(this, &[])?;

            assert_same(&expr, expr.call("geoIntersects", args![geometry])?);
            assert_equals(
                array! { "$geoIntersects" => expected },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

fn provideGeoJsonPolygon(_: &Case, _: &[Value]) -> R {
    let coordinates = array![array![
        array![0, 0],
        array![1, 1],
        array![1, 0],
        array![0, 0]
    ]];

    let json = array! { "type" => "Polygon", "coordinates" => coordinates };

    let expected = array! { "$geometry" => json };

    Ok(
        array! { "array" => array![json, expected], "object" => array![new(POLYGON, args![coordinates])?, expected] },
    )
}

#[test]
fn testGeoWithin() {
    run_with(
        &TEST,
        "testGeoWithin",
        &[provideGeoJsonPolygon],
        |this, a| {
            let geometry = param(a, 0);
            let expected = param(a, 1);
            let expr = createExpr(this, &[])?;

            assert_same(&expr, expr.call("geoWithin", args![geometry])?);
            assert_equals(
                array! { "$geoWithin" => expected },
                expr.call("getQuery", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testGeoWithinBox() {
    run(&TEST, "testGeoWithinBox", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(&expr, expr.call("geoWithinBox", args![1, 2, 3, 4])?);
        assert_equals(
            array! { "$geoWithin" => array! { "$box" => array![array![1, 2], array![3, 4]] } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testGeoWithinCenter() {
    run(&TEST, "testGeoWithinCenter", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(&expr, expr.call("geoWithinCenter", args![1, 2, 3])?);
        assert_equals(
            array! { "$geoWithin" => array! { "$center" => array![array![1, 2], 3] } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testGeoWithinCenterSphere() {
    run(&TEST, "testGeoWithinCenterSphere", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(&expr, expr.call("geoWithinCenterSphere", args![1, 2, 3])?);
        assert_equals(
            array! { "$geoWithin" => array! { "$centerSphere" => array![array![1, 2], 3] } },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testGeoWithinPolygon() {
    run(&TEST, "testGeoWithinPolygon", |this| {
        let expr = createExpr(this, &[])?;
        let expected_query = array! { "$geoWithin" => array! { "$polygon" => array![array![0, 0], array![1, 1], array![1, 0]] } };

        assert_same(
            &expr,
            expr.call(
                "geoWithinPolygon",
                args![array![0, 0], array![1, 1], array![1, 0]],
            )?,
        );
        assert_equals(&expected_query, expr.call("getQuery", &[])?);
        Ok(())
    });
}

#[test]
fn testSetWithAtomic() {
    run(&TEST, "testSetWithAtomic", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("field", args!["a"])?
                .call("set", args![1, true])?,
        );
        assert_equals(
            array! { "$set" => array! { "a" => 1 } },
            expr.call("getNewObj", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testSetWithoutAtomicWithTopLevelField() {
    run(&TEST, "testSetWithoutAtomicWithTopLevelField", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("field", args!["a"])?
                .call("set", args![1, false])?,
        );
        assert_equals(array! { "a" => 1 }, expr.call("getNewObj", &[])?);
        Ok(())
    });
}

#[test]
fn testSetWithoutAtomicWithNestedField() {
    run(&TEST, "testSetWithoutAtomicWithNestedField", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("field", args!["a.b.c"])?
                .call("set", args![1, false])?,
        );
        assert_equals(
            array! { "a" => array! { "b" => array! { "c" => 1 } } },
            expr.call("getNewObj", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testText() {
    run(&TEST, "testText", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(&expr, expr.call("text", args!["foo"])?);
        assert_equals(
            array! { "$text" => array! { "$search" => "foo" } },
            expr.call("getQuery", &[])?,
        );
        assert_null(expr.call("getCurrentField", &[])?);
        Ok(())
    });
}

#[test]
fn testWhere() {
    run(&TEST, "testWhere", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(&expr, expr.call("where", args!["javascript"])?);
        assert_equals(
            array! { "$where" => "javascript" },
            expr.call("getQuery", &[])?,
        );
        assert_null(expr.call("getCurrentField", &[])?);
        Ok(())
    });
}

#[test]
fn testIn() {
    run(&TEST, "testIn", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(&expr, expr.call("in", args![array!["value1", "value2"]])?);
        assert_equals(
            array! { "$in" => array!["value1", "value2"] },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testInWillStripKeysToYieldBsonArray() {
    run(&TEST, "testInWillStripKeysToYieldBsonArray", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("in", args![array! { 1 => "value1", "some" => "value2" }])?,
        );
        assert_equals(
            array! { "$in" => array!["value1", "value2"] },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testNotIn() {
    run(&TEST, "testNotIn", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("notIn", args![array!["value1", "value2"]])?,
        );
        assert_equals(
            array! { "$nin" => array!["value1", "value2"] },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testNotInWillStripKeysToYieldBsonArray() {
    run(&TEST, "testNotInWillStripKeysToYieldBsonArray", |this| {
        let expr = createExpr(this, &[])?;

        assert_same(
            &expr,
            expr.call("notIn", args![array! { 1 => "value1", "some" => "value2" }])?,
        );
        assert_equals(
            array! { "$nin" => array!["value1", "value2"] },
            expr.call("getQuery", &[])?,
        );
        Ok(())
    });
}

fn createExpr(this: &Case, _: &[Value]) -> R {
    let expr = new(EXPR, args![this.dm()])?;
    expr.call(
        "setClassMetadata",
        args![this.dm().call("getClassMetadata", args![USER])?],
    )?;

    Ok(expr.clone())
}

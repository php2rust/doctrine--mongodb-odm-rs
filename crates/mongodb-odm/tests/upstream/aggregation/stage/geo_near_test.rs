//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/GeoNearTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const GEO_NEAR: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\GeoNear";
const STD_CLASS: &str = "stdClass";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\GeoNearTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let geo_near_stage = new(
            GEO_NEAR,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                0,
                0
            ],
        )?;
        geo_near_stage
            .call("distanceField", args!["distance"])?
            .call("field", args!["someField"])?
            .call("equals", args!["someValue"])?;

        let stage = array! { "near" => array![0, 0], "spherical" => false, "distanceField" => "distance", "query" => array! { "someField" => "someValue" } };
        assert_same(
            array! { "$geoNear" => stage },
            geo_near_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("geoNear", args![0, 0])?
            .call("distanceField", args!["distance"])?
            .call("field", args!["someField"])?
            .call("equals", args!["someValue"])?;

        let stage = array! { "near" => array![0, 0], "spherical" => false, "distanceField" => "distance", "query" => array! { "someField" => "someValue" } };
        assert_same(
            array![array! { "$geoNear" => stage }],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testOptionalSettings() {
    run_with(
        &TEST,
        "testOptionalSettings",
        &[provideOptionalSettings],
        |this, a| {
            let field = param(a, 0);
            let value = param(a, 1);
            let geo_near_stage = new(
                GEO_NEAR,
                args![
                    aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                    0,
                    0
                ],
            )?;

            let mut pipeline = geo_near_stage.call("getExpression", &[])?;
            assert_array_not_has_key(&field, pipeline.at("$geoNear")?);

            geo_near_stage.call(&text(&field), args![value])?;
            pipeline = geo_near_stage.call("getExpression", &[])?;

            assert_same(&value, pipeline.at("$geoNear")?.at(&field)?);
            Ok(())
        },
    );
}

fn provideOptionalSettings(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "distanceMultiplier" => array!["distanceMultiplier", 15.0], "includeLocs" => array!["includeLocs", "dist.location"], "maxDistance" => array!["maxDistance", 15.0], "minDistance" => array!["minDistance", 15.0], "num" => array!["num", 15], "uniqueDocs" => array!["uniqueDocs", true] },
    )
}

#[test]
fn testLimitDoesNotCreateExtraStage() {
    run(&TEST, "testLimitDoesNotCreateExtraStage", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("geoNear", args![0, 0])?
            .call("limit", args![1])?;

        let stage = builder.call("getPipeline", &[])?.at(0)?;
        assert_same(array![0, 0], stage.at("$geoNear")?.at("near")?);
        assert_false(stage.at("$geoNear")?.at("spherical")?);
        assert_null(stage.at("$geoNear")?.at("distanceField")?);
        assert_equals(new(STD_CLASS, &[])?, stage.at("$geoNear")?.at("query")?);
        assert_same(1, stage.at("$geoNear")?.at("num")?);
        Ok(())
    });
}

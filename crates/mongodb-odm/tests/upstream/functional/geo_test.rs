//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/GeoTest.php

use crate::php::{test_case as base, *};

const PLACE: &str = "Documents\\Place";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\GeoTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.dm()
        .call("getSchemaManager", &[])?
        .call("ensureDocumentIndexes", args![PLACE])?;
    this.dm().call(
        "persist",
        args![new(
            PLACE,
            args![
                "Central Park",
                array! { "type" => "Point", "coordinates" => array![-73.97, 40.77] },
                "Parks"
            ]
        )?],
    )?;
    this.dm().call(
        "persist",
        args![new(
            PLACE,
            args![
                "Sara D. Roosevelt Park",
                array! { "type" => "Point", "coordinates" => array![-73.9928, 40.7193] },
                "Parks"
            ]
        )?],
    )?;
    this.dm().call(
        "persist",
        args![new(
            PLACE,
            args![
                "Polo Grounds",
                array! { "type" => "Point", "coordinates" => array![-73.9928, 40.7193] },
                "Stadiums"
            ]
        )?],
    )?;
    this.dm().call("flush", &[])?;
    Ok(Value::Null)
}

#[test]
fn testGeoNearWithQuery() {
    run(&TEST, "testGeoNearWithQuery", |this| {
        let pipeline = this
            .dm()
            .call("createAggregationBuilder", args![PLACE])?
            .call("geoNear", args![-73.99279, 40.719296])?
            .call("field", args!["category"])?
            .call("equals", args!["Parks"])?
            .call("distanceField", args!["calculated"])?
            .call("maxDistance", args![2])?
            .call("spherical", args![true])?
            .call("getAggregation", &[])?;

        let results = pipeline.call("execute", &[])?.call("toArray", &[])?;
        assert_count(2, &results);
        assert_same("Sara D. Roosevelt Park", results.at(0)?.at("name")?);
        assert_is_float(results.at(0)?.at("calculated")?);
        Ok(())
    });
}

#[test]
fn testGeoNearWithEmptyQuery() {
    run(&TEST, "testGeoNearWithEmptyQuery", |this| {
        let pipeline = this
            .dm()
            .call("createAggregationBuilder", args![PLACE])?
            .call("geoNear", args![-73.99279, 40.719296])?
            .call("distanceField", args!["dist.calculated"])?
            .call("maxDistance", args![2])?
            .call("includeLocs", args!["dist.location"])?
            .call("spherical", args![true])?
            .call("getAggregation", &[])?;

        let results = pipeline.call("execute", &[])?.call("toArray", &[])?;
        assert_count(3, &results);
        assert_same("Sara D. Roosevelt Park", results.at(0)?.at("name")?);
        assert_is_array(results.at(0)?.at("dist")?);
        assert_is_array(results.at(0)?.at("dist")?.at("location")?);
        assert_is_float(results.at(0)?.at("dist")?.at("calculated")?);
        Ok(())
    });
}

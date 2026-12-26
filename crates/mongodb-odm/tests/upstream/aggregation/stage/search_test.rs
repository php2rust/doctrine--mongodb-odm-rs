//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/SearchTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const POINT: &str = "GeoJson\\Geometry\\Point";
const POLYGON: &str = "GeoJson\\Geometry\\Polygon";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const DATE_TIME: &str = "DateTime";
const USER: &str = "Documents\\User";
const IS_INSTANCE_OF: &str = "PHPUnit\\Framework\\Constraint\\IsInstanceOf";
const ABSTRACT_SEARCH_OPERATOR: &str =
    "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search\\AbstractSearchOperator";
const SEARCH: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search";
const COMPOUND_SEARCH_OPERATOR_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search\\CompoundSearchOperatorInterface";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\SearchTest",
    ..TestClass::BASE
};

fn provideAutocompleteBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Autocomplete required only", array! { "expectedOperator" => array! { "autocomplete" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => "article_title" }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("autocomplete", args!["content", "MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title"])
    }) });

    yielded.pair("Autocomplete with token order", array! { "expectedOperator" => array! { "autocomplete" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => "content", "tokenOrder" => "any" }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("autocomplete", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("tokenOrder", args!["any"])
    }) });

    yielded.pair("Autocomplete with boost score", array! { "expectedOperator" => array! { "autocomplete" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => "article_title", "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("autocomplete", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title"])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("Autocomplete with constant score", array! { "expectedOperator" => array! { "autocomplete" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => "content", "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("autocomplete", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("constantScore", args![1.5])
    }) });

    yielded.pair("Autocomplete with fuzzy search", array! { "expectedOperator" => array! { "autocomplete" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => "content", "fuzzy" => cast_object(array! { "maxEdits" => 1, "prefixLength" => 2, "maxExpansions" => 3 }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("autocomplete", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("fuzzy", args![1, 2, 3])
    }) });
    Ok(yielded.finish())
}

fn provideCompoundBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Compound with single must clause", array! { "expectedOperator" => array! { "compound" => cast_object(array! { "must" => array![cast_object(array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["items.content"], "synonyms" => "mySynonyms" }) })] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("compound", &[])?.call("must", &[])?.call("text", &[])?.call("path", args!["items.content"])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("synonyms", args!["mySynonyms"])
    }) });

    yielded.pair("Compound with multiple must clauses", array! { "expectedOperator" => array! { "compound" => cast_object(array! { "must" => array![cast_object(array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["items.content"], "synonyms" => "mySynonyms" }) }), cast_object(array! { "near" => cast_object(array! { "origin" => 5, "pivot" => 3, "path" => array!["value1", "value2"] }) })] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("compound", &[])?.call("must", &[])?.call("text", &[])?.call("path", args!["items.content"])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("synonyms", args!["mySynonyms"])?.call("near", args![5, 3, "value1", "value2"])
    }) });

    yielded.pair("Compound with must and mustNot clauses", array! { "expectedOperator" => array! { "compound" => cast_object(array! { "must" => array![cast_object(array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["items.content"], "synonyms" => "mySynonyms" }) })], "mustNot" => array![cast_object(array! { "exists" => cast_object(array! { "path" => "hidden" }) })] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("compound", &[])?.call("must", &[])?.call("text", &[])?.call("path", args!["items.content"])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("synonyms", args!["mySynonyms"])?.call("mustNot", &[])?.call("exists", args!["hidden"])
    }) });
    Ok(yielded.finish())
}

fn provideEmbeddedDocumentBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("EmbeddedDocument with single text operator", array! { "expectedOperator" => array! { "embeddedDocument" => cast_object(array! { "path" => "items", "operator" => cast_object(array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["items.content"], "synonyms" => "mySynonyms" }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("embeddedDocument", args!["items"])?.call("text", &[])?.call("path", args!["items.content"])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("synonyms", args!["mySynonyms"])
    }) });
    Ok(yielded.finish())
}

fn provideEmbeddedDocumentCompoundBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("EmbeddedDocument with compound operator", array! { "expectedOperator" => array! { "embeddedDocument" => cast_object(array! { "path" => "items", "operator" => cast_object(array! { "compound" => cast_object(array! { "must" => array![cast_object(array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["items.content"], "synonyms" => "mySynonyms" }) }), cast_object(array! { "near" => cast_object(array! { "origin" => 5, "pivot" => 3, "path" => array!["items.value1"] }) })], "mustNot" => array![cast_object(array! { "exists" => cast_object(array! { "path" => "items.hidden" }) })] }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("embeddedDocument", args!["items"])?.call("compound", &[])?.call("must", &[])?.call("text", &[])?.call("path", args!["items.content"])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("synonyms", args!["mySynonyms"])?.call("near", args![5, 3, "items.value1"])?.call("mustNot", &[])?.call("exists", args!["items.hidden"])
    }) });
    Ok(yielded.finish())
}

fn provideEqualsBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Equals required only", array! { "expectedOperator" => array! { "equals" => cast_object(array! { "path" => "content", "value" => "MongoDB Aggregation Pipeline" }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("equals", args!["content", "MongoDB Aggregation Pipeline"])
    }) });

    yielded.pair("Equals with boost score", array! { "expectedOperator" => array! { "equals" => cast_object(array! { "path" => "content", "value" => "MongoDB Aggregation Pipeline", "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("equals", &[])?.call("path", args!["content"])?.call("value", args!["MongoDB Aggregation Pipeline"])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("Equals with constant score", array! { "expectedOperator" => array! { "equals" => cast_object(array! { "path" => "content", "value" => "MongoDB Aggregation Pipeline", "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("equals", &[])?.call("path", args!["content"])?.call("value", args!["MongoDB Aggregation Pipeline"])?.call("constantScore", args![1.5])
    }) });
    Ok(yielded.finish())
}

fn provideExistsBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Exists required only", array! { "expectedOperator" => array! { "exists" => cast_object(array! { "path" => "article_title" }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("exists", args!["title"])
    }) });
    Ok(yielded.finish())
}

fn provideGeoShapeBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("CompoundedGeoShape required only", array! { "expectedOperator" => array! { "geoShape" => cast_object(array! { "path" => array!["article_title", "location2"], "relation" => "contains", "geometry" => array! { "coordinates" => array![12.345, 23.456], "type" => "Point" } }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("geoShape", args![new(POINT, args![array![12.345, 23.456]])?, "contains", "title", "location2"])
    }) });

    yielded.pair("CompoundedGeoShape with boost score", array! { "expectedOperator" => array! { "geoShape" => cast_object(array! { "path" => array!["location"], "relation" => "contains", "geometry" => array! { "coordinates" => array![12.345, 23.456], "type" => "Point" }, "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("geoShape", &[])?.call("path", args!["location"])?.call("relation", args!["contains"])?.call("geometry", args![new(POINT, args![array![12.345, 23.456]])?])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("CompoundedGeoShape with constant score", array! { "expectedOperator" => array! { "geoShape" => cast_object(array! { "path" => array!["location"], "relation" => "contains", "geometry" => array! { "coordinates" => array![12.345, 23.456], "type" => "Point" }, "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("geoShape", &[])?.call("path", args!["location"])?.call("relation", args!["contains"])?.call("geometry", args![new(POINT, args![array![12.345, 23.456]])?])?.call("constantScore", args![1.5])
    }) });
    Ok(yielded.finish())
}

fn provideGeoWithinBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("GeoWithin box", array! { "expectedOperator" => array! { "geoWithin" => cast_object(array! { "path" => array!["article_title", "location2"], "box" => cast_object(array! { "bottomLeft" => array! { "coordinates" => array![-12.345, -23.456], "type" => "Point" }, "topRight" => array! { "coordinates" => array![12.345, 23.456], "type" => "Point" } }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("geoWithin", args!["title", "location2"])?.call("box", args![new(POINT, args![array![-12.345, -23.456]])?, new(POINT, args![array![12.345, 23.456]])?])
    }) });

    yielded.pair("GeoWithin circle", array! { "expectedOperator" => array! { "geoWithin" => cast_object(array! { "path" => array!["location"], "circle" => cast_object(array! { "center" => array! { "coordinates" => array![12.345, 23.456], "type" => "Point" }, "radius" => 3.14 }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("geoWithin", &[])?.call("path", args!["location"])?.call("circle", args![new(POINT, args![array![12.345, 23.456]])?, 3.14])
    }) });

    yielded.pair("GeoWithin geometry", array! { "expectedOperator" => array! { "geoWithin" => cast_object(array! { "path" => array!["location"], "geometry" => array! { "coordinates" => array![array![array![0, 0], array![0, 4], array![4, 4], array![4, 0], array![0, 0]], array![array![1, 1], array![1, 3], array![3, 3], array![3, 1], array![1, 1]]], "type" => "Polygon" } }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("geoWithin", &[])?.call("path", args!["location"])?.call("geometry", args![new(POLYGON, args![array![array![array![0, 0], array![0, 4], array![4, 4], array![4, 0], array![0, 0]], array![array![1, 1], array![1, 3], array![3, 3], array![3, 1], array![1, 1]]]])?])
    }) });

    yielded.pair("GeoWithin with boost score", array! { "expectedOperator" => array! { "geoWithin" => cast_object(array! { "path" => array!["location"], "circle" => cast_object(array! { "center" => array! { "coordinates" => array![12.345, 23.456], "type" => "Point" }, "radius" => 3.14 }), "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("geoWithin", &[])?.call("path", args!["location"])?.call("circle", args![new(POINT, args![array![12.345, 23.456]])?, 3.14])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("GeoWithin with constant score", array! { "expectedOperator" => array! { "geoWithin" => cast_object(array! { "path" => array!["location"], "circle" => cast_object(array! { "center" => array! { "coordinates" => array![12.345, 23.456], "type" => "Point" }, "radius" => 3.14 }), "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("geoWithin", &[])?.call("path", args!["location"])?.call("circle", args![new(POINT, args![array![12.345, 23.456]])?, 3.14])?.call("constantScore", args![1.5])
    }) });
    Ok(yielded.finish())
}

fn provideMoreLikeThisBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("MoreLikeThis with single like", array! { "expectedOperator" => array! { "moreLikeThis" => cast_object(array! { "like" => array![array! { "article_title" => "The Godfather" }] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("moreLikeThis", args![array! { "title" => "The Godfather" }])
    }) });

    yielded.pair("MoreLikeThis with multiple documents", array! { "expectedOperator" => array! { "moreLikeThis" => cast_object(array! { "like" => array![array! { "article_title" => "The Godfather", "not_mapped_field" => "Some value" }, array! { "article_title" => "The Green Mile" }] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("moreLikeThis", args![array! { "title" => "The Godfather", "not_mapped_field" => "Some value" }, array! { "title" => "The Green Mile" }])
    }) });

    yielded.pair("MoreLikeThis with field names mapping", array! { "expectedOperator" => array! { "moreLikeThis" => cast_object(array! { "like" => array![array! { "disable-at" => new(UTC_DATE_TIME, args![new(DATE_TIME, args!["2020-01-01T00:00:00Z"])?])? }] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("moreLikeThis", args![array! { "disabledAt" => new(DATE_TIME, args!["2020-01-01T00:00:00Z"])? }])
    }), "className" => USER });
    Ok(yielded.finish())
}

fn provideNearBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Near with number", array! { "expectedOperator" => array! { "near" => cast_object(array! { "origin" => 5, "pivot" => 3, "path" => array!["article_title", "value2"] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("near", args![5, 3, "title", "value2"])
    }) });

    let date_value = new(UTC_DATE_TIME, &[])?;

    yielded.pair("Near with date", array! { "expectedOperator" => array! { "near" => cast_object(array! { "origin" => date_value, "pivot" => 2, "path" => array!["createdAt"] }) }, "createOperator" => {
        let date_value = date_value.clone();
        closure(move |a| {
            let stage = param(a, 0);
            stage.call("near", &[])?.call("path", args!["createdAt"])?.call("origin", args![date_value])?.call("pivot", args![2])
        })
    } });

    yielded.pair("Near with point", array! { "expectedOperator" => array! { "near" => cast_object(array! { "origin" => array! { "coordinates" => array![12.345, 23.456], "type" => "Point" }, "pivot" => 2, "path" => array!["createdAt"] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("near", &[])?.call("path", args!["createdAt"])?.call("origin", args![new(POINT, args![array![12.345, 23.456]])?])?.call("pivot", args![2])
    }) });
    Ok(yielded.finish())
}

fn providePhraseBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Phrase required only", array! { "expectedOperator" => array! { "phrase" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("phrase", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])
    }) });

    yielded.pair("Phrase with slop", array! { "expectedOperator" => array! { "phrase" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["content"], "slop" => 3 }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("phrase", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("slop", args![3])
    }) });

    yielded.pair("Phrase with boost score", array! { "expectedOperator" => array! { "phrase" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["content"], "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("phrase", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("Phrase with constant score", array! { "expectedOperator" => array! { "phrase" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["content"], "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("phrase", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("constantScore", args![1.5])
    }) });
    Ok(yielded.finish())
}

fn provideQueryStringBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("QueryString required only", array! { "expectedOperator" => array! { "queryString" => cast_object(array! { "query" => "MongoDB Aggregation Pipeline", "defaultPath" => "article_title" }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("queryString", args!["MongoDB Aggregation Pipeline", "title"])
    }) });

    yielded.pair("QueryString with boost score", array! { "expectedOperator" => array! { "queryString" => cast_object(array! { "query" => "content:pipeline OR title:pipeline", "defaultPath" => "content", "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("queryString", &[])?.call("query", args!["content:pipeline OR title:pipeline"])?.call("defaultPath", args!["content"])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("QueryString with constant score", array! { "expectedOperator" => array! { "queryString" => cast_object(array! { "query" => "content:pipeline OR title:pipeline", "defaultPath" => "content", "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("queryString", &[])?.call("query", args!["content:pipeline OR title:pipeline"])?.call("defaultPath", args!["content"])?.call("constantScore", args![1.5])
    }) });
    Ok(yielded.finish())
}

fn provideRangeBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Range gt only", array! { "expectedOperator" => array! { "range" => cast_object(array! { "path" => array!["article_title", "field2"], "gt" => 5 }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("range", &[])?.call("path", args!["title", "field2"])?.call("gt", args![5])
    }) });

    yielded.pair("Range gte only", array! { "expectedOperator" => array! { "range" => cast_object(array! { "path" => array!["field1", "field2"], "gte" => 5 }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("range", &[])?.call("path", args!["field1", "field2"])?.call("gte", args![5])
    }) });

    yielded.pair("Range lt only", array! { "expectedOperator" => array! { "range" => cast_object(array! { "path" => array!["field1", "field2"], "lt" => 5 }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("range", &[])?.call("path", args!["field1", "field2"])?.call("lt", args![5])
    }) });

    yielded.pair("Range lte only", array! { "expectedOperator" => array! { "range" => cast_object(array! { "path" => array!["field1", "field2"], "lte" => 5 }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("range", &[])?.call("path", args!["field1", "field2"])?.call("lte", args![5])
    }) });

    yielded.pair("Range both bounds", array! { "expectedOperator" => array! { "range" => cast_object(array! { "path" => array!["field1", "field2"], "lte" => 10, "gte" => 5 }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("range", &[])?.call("path", args!["field1", "field2"])?.call("lte", args![10])?.call("gte", args![5])
    }) });

    yielded.pair("Range with boost score", array! { "expectedOperator" => array! { "range" => cast_object(array! { "path" => array!["field1", "field2"], "lte" => 10, "gte" => 5, "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("range", &[])?.call("path", args!["field1", "field2"])?.call("lte", args![10])?.call("gte", args![5])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("Range with constant score", array! { "expectedOperator" => array! { "range" => cast_object(array! { "path" => array!["field1", "field2"], "lte" => 10, "gte" => 5, "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("range", &[])?.call("path", args!["field1", "field2"])?.call("lte", args![10])?.call("gte", args![5])?.call("constantScore", args![1.5])
    }) });
    Ok(yielded.finish())
}

fn provideRegexBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Regex required only", array! { "expectedOperator" => array! { "regex" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("regex", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])
    }) });

    yielded.pair("Regex with allowAnalyzedField true", array! { "expectedOperator" => array! { "regex" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"], "allowAnalyzedField" => true }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("regex", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])?.call("allowAnalyzedField", &[])
    }) });

    yielded.pair("Regex with allowAnalyzedField false", array! { "expectedOperator" => array! { "regex" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"], "allowAnalyzedField" => false }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("regex", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])?.call("allowAnalyzedField", args![false])
    }) });

    yielded.pair("Regex with boost score", array! { "expectedOperator" => array! { "regex" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"], "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("regex", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("Regex with constant score", array! { "expectedOperator" => array! { "regex" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"], "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("regex", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])?.call("constantScore", args![1.5])
    }) });
    Ok(yielded.finish())
}

fn provideTextBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Text required only", array! { "expectedOperator" => array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("text", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])
    }) });

    yielded.pair("Text with synonyms", array! { "expectedOperator" => array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["content"], "synonyms" => "mySynonyms" }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("text", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("synonyms", args!["mySynonyms"])
    }) });

    yielded.pair("Text with boost score", array! { "expectedOperator" => array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["content"], "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("text", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("Text with constant score", array! { "expectedOperator" => array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["content"], "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("text", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("constantScore", args![1.5])
    }) });

    yielded.pair("Text with fuzzy search", array! { "expectedOperator" => array! { "text" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["content"], "fuzzy" => cast_object(array! { "maxEdits" => 1, "prefixLength" => 2, "maxExpansions" => 3 }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("text", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["content"])?.call("fuzzy", args![1, 2, 3])
    }) });
    Ok(yielded.finish())
}

fn provideWildcardBuilders(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("Wildcard required only", array! { "expectedOperator" => array! { "wildcard" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"] }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("wildcard", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])
    }) });

    yielded.pair("Wildcard with allowAnalyzedField true", array! { "expectedOperator" => array! { "wildcard" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"], "allowAnalyzedField" => true }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("wildcard", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])?.call("allowAnalyzedField", &[])
    }) });

    yielded.pair("Wildcard with allowAnalyzedField false", array! { "expectedOperator" => array! { "wildcard" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"], "allowAnalyzedField" => false }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("wildcard", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])?.call("allowAnalyzedField", args![false])
    }) });

    yielded.pair("Wildcard with boost score", array! { "expectedOperator" => array! { "wildcard" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"], "score" => cast_object(array! { "boost" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("wildcard", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])?.call("boostScore", args![1.5])
    }) });

    yielded.pair("Wildcard with constant score", array! { "expectedOperator" => array! { "wildcard" => cast_object(array! { "query" => array!["MongoDB", "Aggregation", "Pipeline"], "path" => array!["article_title", "content"], "score" => cast_object(array! { "constant" => cast_object(array! { "value" => 1.5 }) }) }) }, "createOperator" => closure(|a| {
        let stage = param(a, 0);
        stage.call("wildcard", &[])?.call("query", args!["MongoDB", "Aggregation", "Pipeline"])?.call("path", args!["title", "content"])?.call("constantScore", args![1.5])
    }) });
    Ok(yielded.finish())
}

#[test]
fn testSearchOperators() {
    run_with(
        &TEST,
        "testSearchOperators",
        &[
            provideAutocompleteBuilders,
            provideCompoundBuilders,
            provideEmbeddedDocumentBuilders,
            provideEmbeddedDocumentCompoundBuilders,
            provideEqualsBuilders,
            provideExistsBuilders,
            provideGeoShapeBuilders,
            provideGeoWithinBuilders,
            provideMoreLikeThisBuilders,
            provideNearBuilders,
            providePhraseBuilders,
            provideQueryStringBuilders,
            provideRangeBuilders,
            provideRegexBuilders,
            provideTextBuilders,
            provideWildcardBuilders,
        ],
        |this, a| {
            let expected_operator = param(a, 0);
            let create_operator = param(a, 1);
            let class_name = param(a, 2);
            let base_expected = array! { "index" => "my_search_index", "highlight" => cast_object(array! { "path" => "content", "maxCharsToExamine" => 2, "maxNumPassages" => 3 }), "count" => cast_object(array! { "type" => "lowerBound", "threshold" => 1000 }), "returnStoredSource" => true };

            let search_stage = createSearchStage(this, args![class_name])?;
            search_stage.call("index", args!["my_search_index"])?;

            let result = create_operator.invoke(args![search_stage])?;

            constraint(
                "logicalOr",
                args![
                    new(IS_INSTANCE_OF, args![ABSTRACT_SEARCH_OPERATOR])?,
                    new(IS_INSTANCE_OF, args![SEARCH])?
                ],
            );

            result
                .call("highlight", args!["content", 2, 3])?
                .call("countDocuments", args!["lowerBound", 1000])?
                .call("returnStoredSource", &[])?;

            assert_equals(
                array! { "$search" => cast_object(array_merge(args![base_expected, expected_operator])?) },
                search_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testSearchOperatorsWithSort() {
    run_with(
        &TEST,
        "testSearchOperatorsWithSort",
        &[
            provideAutocompleteBuilders,
            provideCompoundBuilders,
            provideEmbeddedDocumentBuilders,
            provideEqualsBuilders,
            provideExistsBuilders,
            provideGeoShapeBuilders,
            provideGeoWithinBuilders,
            provideMoreLikeThisBuilders,
            provideNearBuilders,
            providePhraseBuilders,
            provideQueryStringBuilders,
            provideRangeBuilders,
            provideRegexBuilders,
            provideTextBuilders,
            provideWildcardBuilders,
        ],
        |this, a| {
            let expected_operator = param(a, 0);
            let create_operator = param(a, 1);
            let class_name = param(a, 2);
            let base_expected = array! { "index" => "my_search_index", "sort" => cast_object(array! { "unused" => array! { "$meta" => "searchScore" }, "date" => -1, "bar" => 1 }) };

            let search_stage = createSearchStage(this, args![class_name])?;
            search_stage.call("index", args!["my_search_index"])?;

            let result = create_operator.invoke(args![search_stage])?;

            constraint(
                "logicalOr",
                args![
                    new(IS_INSTANCE_OF, args![ABSTRACT_SEARCH_OPERATOR])?,
                    new(IS_INSTANCE_OF, args![SEARCH])?
                ],
            );

            result
                .call(
                    "sort",
                    args![array! { "unused" => "searchScore", "date" => -1 }],
                )?
                .call("sort", args![array! { "bar" => 1 }])?;

            assert_equals(
                array! { "$search" => cast_object(array_merge(args![base_expected, expected_operator])?) },
                search_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testSearchCompoundOperators() {
    run_with(
        &TEST,
        "testSearchCompoundOperators",
        &[
            provideAutocompleteBuilders,
            provideEmbeddedDocumentBuilders,
            provideEqualsBuilders,
            provideExistsBuilders,
            provideGeoShapeBuilders,
            provideGeoWithinBuilders,
            provideMoreLikeThisBuilders,
            provideNearBuilders,
            providePhraseBuilders,
            provideQueryStringBuilders,
            provideRangeBuilders,
            provideRegexBuilders,
            provideTextBuilders,
            provideWildcardBuilders,
        ],
        |this, a| {
            let expected_operator = param(a, 0);
            let create_operator = param(a, 1);
            let class_name = param(a, 2);
            let search_stage = createSearchStage(this, args![class_name])?;
            let mut compound = search_stage
                .call("index", args!["my_search_index"])?
                .call("compound", &[])?;

            compound = create_operator.invoke(args![compound.call("must", &[])?])?;
            compound = create_operator.invoke(args![compound.call("mustNot", &[])?])?;
            compound = create_operator.invoke(args![compound.call("should", args![2])?])?;
            compound = create_operator.invoke(args![compound.call("filter", &[])?])?;

            assert_instance_of(COMPOUND_SEARCH_OPERATOR_INTERFACE, &compound);

            let keys = array!["must", "mustNot", "should", "filter"];

            let expected = cast_object(
                array! { "index" => "my_search_index", "compound" => cast_object(array_combine(args![keys, array_map(args![{
                let expected_operator = expected_operator.clone();
                closure(move |a| {
                let value = param(a, 0);
                Ok(array![cast_object(&expected_operator)])
                })
                }, keys])?])?) },
            );

            let mut expected = cast_array(&expected);
            let mut compound = cast_array(expected.at("compound")?);
            compound.write(&[Step::Index("minimumShouldMatch".to_value())], 2)?;
            expected.write(
                &[Step::Index("compound".to_value())],
                cast_object(&compound),
            )?;
            let expected = cast_object(&expected);

            assert_equals(
                array! { "$search" => expected },
                search_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testSearchEmbeddedDocumentOperators() {
    run_with(
        &TEST,
        "testSearchEmbeddedDocumentOperators",
        &[
            provideAutocompleteBuilders,
            provideCompoundBuilders,
            provideEqualsBuilders,
            provideExistsBuilders,
            provideGeoShapeBuilders,
            provideGeoWithinBuilders,
            provideMoreLikeThisBuilders,
            provideNearBuilders,
            providePhraseBuilders,
            provideQueryStringBuilders,
            provideRangeBuilders,
            provideRegexBuilders,
            provideTextBuilders,
            provideWildcardBuilders,
        ],
        |this, a| {
            let expected_operator = param(a, 0);
            let create_operator = param(a, 1);
            let class_name = param(a, 2);
            let search_stage = createSearchStage(this, args![class_name])?;
            let embedded = search_stage
                .call("index", args!["my_search_index"])?
                .call("embeddedDocument", args!["foo"])?;

            create_operator.invoke(args![embedded])?;

            let expected = cast_object(
                array! { "index" => "my_search_index", "embeddedDocument" => cast_object(array! { "path" => "foo", "operator" => cast_object(&expected_operator) }) },
            );

            assert_equals(
                array! { "$search" => expected },
                search_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testSearchOperatorsWithSearchBefore() {
    run_with(
        &TEST,
        "testSearchOperatorsWithSearchBefore",
        &[provideAutocompleteBuilders],
        |this, a| {
            let expected_operator = param(a, 0);
            let create_operator = param(a, 1);
            let class_name = param(a, 2);
            let base_expected = array! { "index" => "my_search_index", "highlight" => cast_object(array! { "path" => "content", "maxCharsToExamine" => 2, "maxNumPassages" => 3 }), "count" => cast_object(array! { "type" => "lowerBound", "threshold" => 1000 }), "returnStoredSource" => true, "searchBefore" => "marker" };

            let search_stage = createSearchStage(this, args![class_name])?;
            search_stage
                .call("index", args!["my_search_index"])?
                .call("searchBefore", args!["marker"])?;

            let result = create_operator.invoke(args![search_stage])?;

            constraint(
                "logicalOr",
                args![
                    new(IS_INSTANCE_OF, args![ABSTRACT_SEARCH_OPERATOR])?,
                    new(IS_INSTANCE_OF, args![SEARCH])?
                ],
            );

            result
                .call("highlight", args!["content", 2, 3])?
                .call("countDocuments", args!["lowerBound", 1000])?
                .call("returnStoredSource", &[])?;

            assert_equals(
                array! { "$search" => cast_object(array_merge(args![base_expected, expected_operator])?) },
                search_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testSearchOperatorsWithSearchAfter() {
    run_with(
        &TEST,
        "testSearchOperatorsWithSearchAfter",
        &[provideAutocompleteBuilders],
        |this, a| {
            let expected_operator = param(a, 0);
            let create_operator = param(a, 1);
            let class_name = param(a, 2);
            let base_expected = array! { "index" => "my_search_index", "highlight" => cast_object(array! { "path" => "content", "maxCharsToExamine" => 2, "maxNumPassages" => 3 }), "count" => cast_object(array! { "type" => "lowerBound", "threshold" => 1000 }), "returnStoredSource" => true, "searchAfter" => "marker" };

            let search_stage = createSearchStage(this, args![class_name])?;
            search_stage
                .call("index", args!["my_search_index"])?
                .call("searchAfter", args!["marker"])?;

            let result = create_operator.invoke(args![search_stage])?;

            constraint(
                "logicalOr",
                args![
                    new(IS_INSTANCE_OF, args![ABSTRACT_SEARCH_OPERATOR])?,
                    new(IS_INSTANCE_OF, args![SEARCH])?
                ],
            );

            result
                .call("highlight", args!["content", 2, 3])?
                .call("countDocuments", args!["lowerBound", 1000])?
                .call("returnStoredSource", &[])?;

            assert_equals(
                array! { "$search" => cast_object(array_merge(args![base_expected, expected_operator])?) },
                search_stage.call("getExpression", &[])?,
            );
            Ok(())
        },
    );
}

fn createSearchStage(this: &Case, a: &[Value]) -> R {
    let mut class_name = param(a, 0);
    if class_name.is_null() {
        class_name = CMS_ARTICLE.to_value();
    }

    new(
        SEARCH,
        args![
            aggregation_test_trait::getTestAggregationBuilder(this, args![class_name])?,
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("getDocumentPersister", args![class_name])?
        ],
    )
}

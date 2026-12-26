//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/TimeSeriesTest.php

use crate::php::{test_case as base, *};

const TIME_SERIES_DOCUMENT: &str = "Documents\\TimeSeries\\TimeSeriesDocument";
const DATE_TIME: &str = "DateTime";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TimeSeriesTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    base::requireMongoDB63(
        this,
        args!["Time series tests require MonogDB 6.3 or newer"],
    )?;
    Ok(Value::Null)
}

#[test]
fn testCreateTimeSeriesCollection() {
    run(&TEST, "testCreateTimeSeriesCollection", |this| {
        createTimeSeriesCollection(this, args![TIME_SERIES_DOCUMENT])?;

        let indexes = iterator_to_array(args![
            this.dm()
                .call("getDocumentCollection", args![TIME_SERIES_DOCUMENT])?
                .call("listIndexes", &[])?
        ])?;

        assert_count(1, &indexes);

        assert_same(
            array! { "metadata" => 1, "time" => 1 },
            indexes.at(0)?.at("key")?,
        );
        Ok(())
    });
}

#[test]
fn testCreateTimeSeriesDocumentWithoutId() {
    run(&TEST, "testCreateTimeSeriesDocumentWithoutId", |this| {
        createTimeSeriesCollection(this, args![TIME_SERIES_DOCUMENT])?;

        let document = new(TIME_SERIES_DOCUMENT, &[])?;
        document.set("time", new(DATE_TIME, args!["2025-02-05T08:53:12+00:00"])?)?;
        document.set("value", 9)?;
        document.set("metadata", "energy")?;

        this.dm().call("persist", args![document])?;
        this.dm()
            .call("flush", args![array! { "withTransaction" => false }])?;

        assert_count(
            1,
            this.dm()
                .call("getDocumentCollection", args![TIME_SERIES_DOCUMENT])?
                .call("find", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testCreateTimeSeriesDocumentWithId() {
    run(&TEST, "testCreateTimeSeriesDocumentWithId", |this| {
        createTimeSeriesCollection(this, args![TIME_SERIES_DOCUMENT])?;

        let document = new(TIME_SERIES_DOCUMENT, &[])?;
        document.set("id", text(&new(OBJECT_ID, &[])?))?;
        document.set("time", new(DATE_TIME, args!["2025-02-05T08:53:12+00:00"])?)?;
        document.set("value", 9)?;
        document.set("metadata", "energy")?;

        this.dm().call("persist", args![document])?;
        this.dm()
            .call("flush", args![array! { "withTransaction" => false }])?;

        assert_count(
            1,
            this.dm()
                .call("getDocumentCollection", args![TIME_SERIES_DOCUMENT])?
                .call("find", &[])?,
        );
        Ok(())
    });
}

fn createTimeSeriesCollection(this: &Case, a: &[Value]) -> R {
    let document_class = param(a, 0);
    this.dm()
        .call("getSchemaManager", &[])?
        .call("createDocumentCollection", args![document_class])?;
    this.dm()
        .call("getSchemaManager", &[])?
        .call("ensureDocumentIndexes", args![document_class])?;
    Ok(Value::Null)
}

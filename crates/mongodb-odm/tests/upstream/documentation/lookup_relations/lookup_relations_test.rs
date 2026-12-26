//! Upstream: doctrine/mongodb-odm tests/Documentation/LookupRelations/LookupRelationsTest.php

use crate::php::{test_case as base, *};

const ITEM: &str = "Documentation\\LookupRelations\\Item";
const USER: &str = "Documentation\\LookupRelations\\User";
const ORDER: &str = "Documentation\\LookupRelations\\Order";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const ORDER_RESULT: &str = "Documentation\\LookupRelations\\OrderResult";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const USER_RESULT: &str = "Documentation\\LookupRelations\\UserResult";

const TEST: TestClass = TestClass {
    name: "Documentation\\LookupRelations\\LookupRelationsTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    let items = array_map(args![
        {
            let this = this.clone();
            closure(move |a| {
                let name = param(a, 0);
                let this = &this;
                let item = new(ITEM, args![name])?;
                this.dm().call("persist", args![item])?;

                Ok(item.clone())
            })
        },
        array!["Wheel", "Gravel bike", "Handlebars", "Sattle", "Pedals"]
    ])?;

    let user1 = new(USER, args!["Jacques Anquetil"])?;
    let user2 = new(USER, args!["Eddy Merckx"])?;
    this.dm().call("persist", args![user1])?;
    this.dm().call("persist", args![user2])?;

    let mut order = new(ORDER, &[])?;
    order.set("date", new(DATE_TIME_IMMUTABLE, args!["1982-09-01"])?)?;
    order.set("user", &user1)?;
    order.get("items")?.call("add", args![items.at(0)?])?;
    order.get("items")?.call("add", args![items.at(2)?])?;
    order.get("items")?.call("add", args![items.at(4)?])?;
    this.dm().call("persist", args![order])?;

    // Empty order
    order = new(ORDER, &[])?;
    order.set("date", new(DATE_TIME_IMMUTABLE, args!["1974-07-01"])?)?;
    order.set("user", &user1)?;
    this.dm().call("persist", args![order])?;

    order = new(ORDER, &[])?;
    order.set("date", new(DATE_TIME_IMMUTABLE, args!["1965-05-01"])?)?;
    order.set("user", &user2)?;
    order.get("items")?.call("add", args![items.at(0)?])?;
    this.dm().call("persist", args![order])?;

    this.dm().call("flush", &[])?;
    this.dm().call("clear", &[])?;
    Ok(Value::Null)
}

#[test]
fn testLookupReference() {
    run(&TEST, "testLookupReference", |this| {
        let aggregation = this
            .dm()
            .call("createAggregationBuilder", args![ORDER])?
            .call("sort", args!["date", "asc"])?
            .call("lookup", args!["items"])?
            .call("alias", args!["items"])?
            .call("lookup", args!["user"])?
            .call("alias", args!["user"])?
            .call("unwind", args!["$user"])?
            .call("getAggregation", &[])?;

        let results = iterator_to_array(args![aggregation])?;

        assert_count(3, &results);
        assert_is_array(results.at(0)?);
        assert_instance_of(UTC_DATE_TIME, results.at(0)?.at("date")?);
        assert_is_array(results.at(0)?.at("items")?);
        assert_same("Wheel", results.at(0)?.at("items")?.at(0)?.at("name")?);
        assert_is_array(results.at(0)?.at("user")?);
        assert_same("Eddy Merckx", results.at(0)?.at("user")?.at("name")?);
        Ok(())
    });
}

#[test]
fn testLookupReferenceWithHydratation() {
    run(&TEST, "testLookupReferenceWithHydratation", |this| {
        let aggregation = this
            .dm()
            .call("createAggregationBuilder", args![ORDER])?
            .call("hydrate", args![ORDER_RESULT])?
            .call("sort", args!["date", "asc"])?
            .call("lookup", args!["items"])?
            .call("alias", args!["items"])?
            .call("lookup", args!["user"])?
            .call("alias", args!["user"])?
            .call("unwind", args!["$user"])?
            .call("getAggregation", &[])?;

        let results = iterator_to_array(args![aggregation])?;

        assert_count(3, &results);
        assert_instance_of(ORDER_RESULT, results.at(0)?);
        assert_same("Wheel", results.at(0)?.get("items")?.at(0)?.get("name")?);
        assert_same("Eddy Merckx", results.at(0)?.get("user")?.get("name")?);
        Ok(())
    });
}

#[test]
fn testLookupReverseReference() {
    run(&TEST, "testLookupReverseReference", |this| {
        let aggregation = this
            .dm()
            .call("createAggregationBuilder", args![USER])?
            .call("sort", args!["name", "asc"])?
            .call("lookup", args!["Order"])?
            .call("alias", args!["orders"])?
            .call("localField", args!["id"])?
            .call("foreignField", args!["user"])?
            .call("getAggregation", &[])?;

        let results = iterator_to_array(args![aggregation])?;

        assert_count(2, &results);
        assert_is_array(results.at(0)?);
        assert_same("Eddy Merckx", results.at(0)?.at("name")?);
        assert_is_array(results.at(0)?.at("orders")?);
        assert_count(1, results.at(0)?.at("orders")?);
        assert_instance_of(
            OBJECT_ID,
            results.at(0)?.at("orders")?.at(0)?.at("items")?.at(0)?,
        );
        Ok(())
    });
}

#[test]
fn testLookupSecondLevelWithHydratation() {
    run(&TEST, "testLookupSecondLevelWithHydratation", |this| {
        let aggregation = this
            .dm()
            .call("createAggregationBuilder", args![USER])?
            .call("hydrate", args![USER_RESULT])?
            .call("lookup", args!["Order"])?
            .call("alias", args!["orders"])?
            .call("localField", args!["_id"])?
            .call("foreignField", args!["user"])?
            .call("unwind", args!["$orders"])?
            .call("preserveNullAndEmptyArrays", args![true])?
            .call("lookup", args!["Item"])?
            .call("alias", args!["orders.items"])?
            .call("localField", args!["orders.items"])?
            .call("foreignField", args!["_id"])?
            .call("group", &[])?
            .call("field", args!["id"])?
            .call("expression", args!["$_id"])?
            .call("field", args!["root"])?
            .call("first", args!["$$ROOT"])?
            .call("field", args!["orders"])?
            .call("push", args!["$orders"])?
            .call("replaceRoot", &[])?
            .call(
                "mergeObjects",
                args![array!["$root", array! { "orders" => "$orders" }]],
            )?
            .call("sort", args!["name", "asc"])?
            .call("getAggregation", &[])?;

        let results = iterator_to_array(args![aggregation])?;

        assert_count(2, &results);
        assert_instance_of(USER_RESULT, results.at(0)?);
        assert_same("Eddy Merckx", results.at(0)?.get("name")?);
        assert_count(1, results.at(0)?.get("orders")?);
        assert_same(
            "Wheel",
            results
                .at(0)?
                .get("orders")?
                .at(0)?
                .get("items")?
                .at(0)?
                .get("name")?,
        );
        Ok(())
    });
}

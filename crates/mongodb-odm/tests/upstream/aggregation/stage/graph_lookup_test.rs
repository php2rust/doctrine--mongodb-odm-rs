//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/Stage/GraphLookupTest.php

use crate::php::*;
use crate::upstream::aggregation::aggregation_test_trait;

const GRAPH_LOOKUP: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\GraphLookup";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const USER: &str = "Documents\\User";
const EMPLOYEE: &str = "Documents\\GraphLookup\\Employee";
const REPORTING_HIERARCHY: &str = "Documents\\GraphLookup\\ReportingHierarchy";
const TRAVELLER: &str = "Documents\\GraphLookup\\Traveller";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const AIRPORT: &str = "Documents\\GraphLookup\\Airport";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Aggregation\\Stage\\GraphLookupTest",
    ..TestClass::BASE
};

#[test]
fn testStage() {
    run(&TEST, "testStage", |this| {
        let graph_lookup_stage = new(
            GRAPH_LOOKUP,
            args![
                aggregation_test_trait::getTestAggregationBuilder(this, &[])?,
                "employees",
                this.dm(),
                new(CLASS_METADATA, args![USER])?
            ],
        )?;
        graph_lookup_stage
            .call("startWith", args!["$reportsTo"])?
            .call("connectFromField", args!["reportsTo"])?
            .call("connectToField", args!["name"])?
            .call("alias", args!["reportingHierarchy"])?;

        assert_equals(
            array! { "$graphLookup" => array! { "from" => "employees", "startWith" => "$reportsTo", "connectFromField" => "reportsTo", "connectToField" => "name", "as" => "reportingHierarchy", "restrictSearchWithMatch" => cast_object(array![]) } },
            graph_lookup_stage.call("getExpression", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFromBuilder() {
    run(&TEST, "testFromBuilder", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("graphLookup", args!["employees"])?
            .call("startWith", args!["$reportsTo"])?
            .call("connectFromField", args!["reportsTo"])?
            .call("connectToField", args!["name"])?
            .call("alias", args!["reportingHierarchy"])?;

        assert_equals(
            array![
                array! { "$graphLookup" => array! { "from" => "employees", "startWith" => "$reportsTo", "connectFromField" => "reportsTo", "connectToField" => "name", "as" => "reportingHierarchy", "restrictSearchWithMatch" => cast_object(array![]) } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testWithMatch() {
    run(&TEST, "testWithMatch", |this| {
        let builder = aggregation_test_trait::getTestAggregationBuilder(this, &[])?;
        builder
            .call("graphLookup", args!["employees"])?
            .call("startWith", args!["$reportsTo"])?
            .call("restrictSearchWithMatch", &[])?
            .call("field", args!["hobbies"])?
            .call("equals", args!["golf"])?
            .call("connectFromField", args!["reportsTo"])?
            .call("connectToField", args!["name"])?
            .call("alias", args!["reportingHierarchy"])?
            .call("maxDepth", args![1])?
            .call("depthField", args!["depth"])?;

        assert_same(
            array![
                array! { "$graphLookup" => array! { "from" => "employees", "startWith" => "$reportsTo", "connectFromField" => "reportsTo", "connectToField" => "name", "as" => "reportingHierarchy", "restrictSearchWithMatch" => array! { "hobbies" => "golf" }, "maxDepth" => 1, "depthField" => "depth" } }
            ],
            builder.call("getPipeline", &[])?,
        );
        Ok(())
    });
}

fn provideEmployeeAggregations(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "owningSide" => array! { "addGraphLookupStage" => closure(|a| {
        let builder = param(a, 0);
        builder.call("graphLookup", args!["reportsTo"])?.call("alias", args!["reportingHierarchy"])?;
        Ok(Value::Null)
        }), "expectedFields" => array! { "startWith" => "$reportsTo.id", "connectFromField" => "reportsTo.id", "connectToField" => "_id" } }, "owningSideId" => array! { "addGraphLookupStage" => closure(|a| {
        let builder = param(a, 0);
        builder.call("graphLookup", args!["reportsToId"])?.call("alias", args!["reportingHierarchy"])?;
        Ok(Value::Null)
        }), "expectedFields" => array! { "startWith" => "$reportsToId", "connectFromField" => "reportsToId", "connectToField" => "_id" } }, "inverseSide" => array! { "addGraphLookupStage" => closure(|a| {
        let builder = param(a, 0);
        builder.call("graphLookup", args!["reportingEmployees"])?.call("alias", args!["reportingHierarchy"])?;
        Ok(Value::Null)
        }), "expectedFields" => array! { "startWith" => "$reportsTo.id", "connectFromField" => "reportsTo.id", "connectToField" => "_id" } } },
    )
}

#[test]
fn testWithEmployees() {
    run_with(
        &TEST,
        "testWithEmployees",
        &[provideEmployeeAggregations],
        |this, a| {
            let add_graph_lookup_stage = param(a, 0);
            let expected_fields = param(a, 1);
            insertEmployeeTestData(this, &[])?;

            let builder = this
                .dm()
                .call("createAggregationBuilder", args![EMPLOYEE])?;
            builder.call("hydrate", args![REPORTING_HIERARCHY])?;
            add_graph_lookup_stage.invoke(args![builder])?;

            let expected_pipeline = array![
                array! { "$graphLookup" => array_merge(args![array! { "from" => "Employee", "as" => "reportingHierarchy", "restrictSearchWithMatch" => cast_object(array![]) }, expected_fields])? }
            ];

            assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

            let result = builder.call("getAggregation", &[])?;

            assert_count(6, &result);
            for (_, reporting_hierarchy) in result.each()? {
                assert_instance_of(REPORTING_HIERARCHY, &reporting_hierarchy);
                if identical(reporting_hierarchy.get("name")?, "Dev") {
                    continue;
                }

                assert_greater_than(
                    0,
                    Value::Int(reporting_hierarchy.get("reportingHierarchy")?.count()?),
                );
            }
            Ok(())
        },
    );
}

fn provideTravellerAggregations(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "owningSide" => array! { "addGraphLookupStage" => closure(|a| {
        let builder = param(a, 0);
        builder.call("graphLookup", args!["nearestAirport"])?.call("connectFromField", args!["connections"])?.call("maxDepth", args![2])?.call("depthField", args!["numConnections"])?.call("alias", args!["destinations"])?;
        Ok(Value::Null)
        }), "expectedFields" => array! { "startWith" => "$nearestAirport.id", "connectFromField" => "connections.id", "connectToField" => "_id" } }, "owningSideId" => array! { "addGraphLookupStage" => closure(|a| {
        let builder = param(a, 0);
        builder.call("graphLookup", args!["nearestAirportId"])?.call("connectFromField", args!["connectionIds"])?.call("maxDepth", args![2])?.call("depthField", args!["numConnections"])?.call("alias", args!["destinations"])?;
        Ok(Value::Null)
        }), "expectedFields" => array! { "startWith" => "$nearestAirportId", "connectFromField" => "connectionIds", "connectToField" => "_id" } } },
    )
}

#[test]
fn testWithTraveller() {
    run_with(
        &TEST,
        "testWithTraveller",
        &[provideTravellerAggregations],
        |this, a| {
            let add_graph_lookup_stage = param(a, 0);
            let expected_fields = param(a, 1);
            insertTravellerTestData(this, &[])?;

            let builder = this
                .dm()
                .call("createAggregationBuilder", args![TRAVELLER])?;
            add_graph_lookup_stage.invoke(args![builder])?;

            let expected_pipeline = array![
                array! { "$graphLookup" => array_merge(args![array! { "from" => "Airport", "as" => "destinations", "maxDepth" => 2, "depthField" => "numConnections", "restrictSearchWithMatch" => cast_object(array![]) }, expected_fields])? }
            ];

            assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);

            let result = iterator_to_array(args![builder.call("getAggregation", &[])?])?;

            assert_count(3, &result);
            Ok(())
        },
    );
}

#[test]
fn testWithUnmappedFields() {
    run(&TEST, "testWithUnmappedFields", |this| {
        let builder = this.dm().call("createAggregationBuilder", args![USER])?;

        builder
            .call("graphLookup", args!["someCollection"])?
            .call("startWith", args!["$someExpression"])?
            .call("connectFromField", args!["selfReference"])?
            .call("connectToField", args!["target"])?
            .call("alias", args!["targets"])?;

        let expected_pipeline = array![
            array! { "$graphLookup" => array! { "from" => "someCollection", "startWith" => "$someExpression", "connectFromField" => "selfReference", "connectToField" => "target", "as" => "targets", "restrictSearchWithMatch" => cast_object(array![]) } }
        ];

        assert_equals(&expected_pipeline, builder.call("getPipeline", &[])?);
        Ok(())
    });
}

#[test]
fn testWithconnectFromFieldToDifferentTargetClass() {
    run(
        &TEST,
        "testWithconnectFromFieldToDifferentTargetClass",
        |this| {
            let builder = this.dm().call("createAggregationBuilder", args![USER])?;
            expect_exception(MAPPING_EXCEPTION)
                .message("Reference must target the document itself.")
                .thrown_by(|| {
                    builder
                        .call("graphLookup", args!["accountSimple"])?
                        .call("connectFromField", args!["user"])?
                        .call("alias", args!["targets"])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

fn insertEmployeeTestData(this: &Case, _: &[Value]) -> R {
    let dev = new(EMPLOYEE, args!["Dev"])?;
    let eliot = new(EMPLOYEE, args!["Eliot", dev])?;
    let ron = new(EMPLOYEE, args!["Ron", eliot])?;
    let andrew = new(EMPLOYEE, args!["Andrew", eliot])?;
    let asya = new(EMPLOYEE, args!["Asya", ron])?;
    let dan = new(EMPLOYEE, args!["Dan", andrew])?;

    this.dm().call("persist", args![asya])?;
    this.dm().call("persist", args![dan])?;
    this.dm().call("flush", &[])?;
    Ok(Value::Null)
}

fn insertTravellerTestData(this: &Case, _: &[Value]) -> R {
    let jfk = new(AIRPORT, args!["JFK"])?;
    let bos = new(AIRPORT, args!["BOS"])?;
    let ord = new(AIRPORT, args!["ORD"])?;
    let pwm = new(AIRPORT, args!["PWM"])?;
    let lhr = new(AIRPORT, args!["LHR"])?;

    jfk.call("addConnection", args![bos])?;
    jfk.call("addConnection", args![ord])?;
    bos.call("addConnection", args![pwm])?;
    lhr.call("addConnection", args![pwm])?;

    let dev = new(TRAVELLER, args!["Dev", jfk])?;
    let eliot = new(TRAVELLER, args!["Eliot", jfk])?;
    let jeff = new(TRAVELLER, args!["Jeff", bos])?;

    this.dm().call("persist", args![dev])?;
    this.dm().call("persist", args![eliot])?;
    this.dm().call("persist", args![jeff])?;
    this.dm().call("persist", args![jfk])?;
    this.dm().call("persist", args![bos])?;
    this.dm().call("persist", args![ord])?;
    this.dm().call("persist", args![pwm])?;
    this.dm().call("persist", args![lhr])?;

    this.dm().call("flush", &[])?;
    Ok(Value::Null)
}

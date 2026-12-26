//! Upstream: doctrine/mongodb-odm tests/Tests/Query/FilterCollectionTest.php

use crate::php::*;

const BSON_FILTER: &str = "Doctrine\\ODM\\MongoDB\\Query\\Filter\\BsonFilter";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const FILTER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Query\\Filter\\Filter";
const USER: &str = "Documents\\User";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Query\\FilterCollectionTest",
    ..TestClass::BASE
};

pub fn testEnable_value(this: &Case, _: &[Value]) -> R {
    let filter_collection = this.dm().call("getFilterCollection", &[])?;

    assert_empty(filter_collection.call("getEnabledFilters", &[])?);

    filter_collection.call("enable", args!["testFilter"])?;

    let enabled_filters = filter_collection.call("getEnabledFilters", &[])?;
    assert_count(1, &enabled_filters);
    assert_contains_only_instances_of(BSON_FILTER, &enabled_filters);

    filter_collection.call("disable", args!["testFilter"])?;
    assert_empty(filter_collection.call("getEnabledFilters", &[])?);
    Ok(Value::Null)
}

#[test]
fn testEnable() {
    run(&TEST, "testEnable", |this| {
        testEnable_value(this, &[])?;
        Ok(())
    });
}

#[test]
fn testHasFilter() {
    run(&TEST, "testHasFilter", |this| {
        let filter_collection = this.dm().call("getFilterCollection", &[])?;

        assert_true(filter_collection.call("has", args!["testFilter"])?);
        assert_false(filter_collection.call("has", args!["fakeFilter"])?);
        Ok(())
    });
}

#[test]
fn testIsEnabled() {
    run(&TEST, "testIsEnabled", |this| {
        let a = &[testEnable_value(this, &[])?];
        let filter_collection = this.dm().call("getFilterCollection", &[])?;

        assert_false(filter_collection.call("isEnabled", args!["testFilter"])?);

        filter_collection.call("enable", args!["testFilter"])?;

        assert_true(filter_collection.call("isEnabled", args!["testFilter"])?);
        Ok(())
    });
}

#[test]
fn testGetFilterInvalidArgument() {
    run(&TEST, "testGetFilterInvalidArgument", |this| {
        let filter_collection = this.dm().call("getFilterCollection", &[])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
            filter_collection.call("getFilter", args!["testFilter"])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testGetFilter() {
    run(&TEST, "testGetFilter", |this| {
        let filter_collection = this.dm().call("getFilterCollection", &[])?;
        filter_collection.call("enable", args!["testFilter"])?;
        assert_instance_of(
            FILTER,
            filter_collection.call("getFilter", args!["testFilter"])?,
        );
        Ok(())
    });
}

#[test]
fn testGetFilterCriteria() {
    run(&TEST, "testGetFilterCriteria", |this| {
        let class_value = this.dm().call("getClassMetadata", args![USER])?;
        let filter_collection = this.dm().call("getFilterCollection", &[])?;

        assert_empty(filter_collection.call("getFilterCriteria", args![class_value])?);

        filter_collection.call("enable", args!["testFilter"])?;
        let test_filter = filter_collection.call("getFilter", args!["testFilter"])?;
        test_filter.call("setParameter", args!["class", USER])?;
        test_filter.call("setParameter", args!["field", "username"])?;
        test_filter.call("setParameter", args!["value", "Tim"])?;

        assert_same(
            array! { "username" => "Tim" },
            filter_collection.call("getFilterCriteria", args![class_value])?,
        );
        Ok(())
    });
}

#[test]
fn testGetFilterCriteriaMergesCriteria() {
    run(&TEST, "testGetFilterCriteriaMergesCriteria", |this| {
        let class_value = this.dm().call("getClassMetadata", args![USER])?;
        let filter_collection = this.dm().call("getFilterCollection", &[])?;

        filter_collection.call("enable", args!["testFilter"])?;
        let mut test_filter = filter_collection.call("getFilter", args!["testFilter"])?;
        test_filter.call("setParameter", args!["class", USER])?;
        test_filter.call("setParameter", args!["field", "username"])?;
        test_filter.call("setParameter", args!["value", "Tim"])?;

        filter_collection.call("enable", args!["testFilter2"])?;
        test_filter = filter_collection.call("getFilter", args!["testFilter2"])?;
        test_filter.call("setParameter", args!["class", USER])?;
        test_filter.call("setParameter", args!["field", "username"])?;
        test_filter.call("setParameter", args!["value", "John"])?;

        let expected_criteria = array! { "$and" => array![array! { "username" => "Tim" }, array! { "username" => "John" }] };

        assert_same(
            &expected_criteria,
            filter_collection.call("getFilterCriteria", args![class_value])?,
        );
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/FilterTest.php

use crate::php::{test_case as base, *};

const GROUP: &str = "Documents\\Group";
const PROFILE: &str = "Documents\\Profile";
const USER: &str = "Documents\\User";
const DOCUMENT_NOT_FOUND_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\DocumentNotFoundException";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\FilterTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    // Creating collections before inserting data helps avoid aborted transactions on sharded clusters
    // Without this, the transaction fails because an "error from cluster data placement"
    let sm = this.dm().call("getSchemaManager", &[])?;
    sm.call("createDocumentCollection", args![GROUP])?;
    sm.call("createDocumentCollection", args![PROFILE])?;
    sm.call("createDocumentCollection", args![USER])?;

    this.set("ids", array![])?;

    let group_a = new(GROUP, args!["groupA"])?;
    let group_b = new(GROUP, args!["groupB"])?;

    let profile = new(PROFILE, &[])?;
    profile.call("setFirstName", args!["Timothy"])?;

    let tim = new(USER, &[])?;
    tim.call("setUsername", args!["Tim"])?;
    tim.call("setHits", args![10])?;
    tim.call("addGroup", args![group_a])?;
    tim.call("addGroup", args![group_b])?;
    tim.call("setProfile", args![profile])?;
    this.dm().call("persist", args![tim])?;

    let john = new(USER, &[])?;
    john.call("setUsername", args!["John"])?;
    john.call("setHits", args![10])?;
    this.dm().call("persist", args![john])?;

    this.dm().call("flush", &[])?;
    this.dm().call("clear", &[])?;

    this.write(&[property_step("ids"), at("tim")], tim.call("getId", &[])?)?;
    this.write(
        &[property_step("ids"), at("john")],
        john.call("getId", &[])?,
    )?;

    this.set("fc", this.dm().call("getFilterCollection", &[])?)?;
    Ok(Value::Null)
}

fn enableUserFilter(this: &Case, _: &[Value]) -> R {
    this.get("fc")?.call("enable", args!["testFilter"])?;
    let test_filter = this.get("fc")?.call("getFilter", args!["testFilter"])?;
    test_filter.call("setParameter", args!["class", USER])?;
    test_filter.call("setParameter", args!["field", "username"])?;
    test_filter.call("setParameter", args!["value", "Tim"])?;
    Ok(Value::Null)
}

fn enableGroupFilter(this: &Case, _: &[Value]) -> R {
    this.get("fc")?.call("enable", args!["testFilter"])?;
    let test_filter = this.get("fc")?.call("getFilter", args!["testFilter"])?;
    test_filter.call("setParameter", args!["class", GROUP])?;
    test_filter.call("setParameter", args!["field", "name"])?;
    test_filter.call("setParameter", args!["value", "groupA"])?;
    Ok(Value::Null)
}

fn enableProfileFilter(this: &Case, _: &[Value]) -> R {
    this.get("fc")?.call("enable", args!["testFilter"])?;
    let test_filter = this.get("fc")?.call("getFilter", args!["testFilter"])?;
    test_filter.call("setParameter", args!["class", PROFILE])?;
    test_filter.call("setParameter", args!["field", "firstname"])?;
    test_filter.call("setParameter", args!["value", "Something Else"])?;
    Ok(Value::Null)
}

#[test]
fn testRepositoryFind() {
    run(&TEST, "testRepositoryFind", |this| {
        assert_equals(array!["John", "Tim"], getUsernamesWithFind(this, &[])?);

        enableUserFilter(this, &[])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["Tim"], getUsernamesWithFind(this, &[])?);

        this.get("fc")?.call("disable", args!["testFilter"])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["John", "Tim"], getUsernamesWithFind(this, &[])?);
        Ok(())
    });
}

fn getUsernamesWithFind(this: &Case, _: &[Value]) -> R {
    let repository = this.dm().call("getRepository", args![USER])?;

    let tim = repository.call("find", args![this.get("ids")?.at("tim")?])?;
    let john = repository.call("find", args![this.get("ids")?.at("john")?])?;

    let mut usernames = array![];

    if !tim.is_null() {
        usernames.write(&[Step::Push], tim.call("getUsername", &[])?)?;
    }

    if !john.is_null() {
        usernames.write(&[Step::Push], john.call("getUsername", &[])?)?;
    }

    sort(&mut usernames)?;

    Ok(usernames.clone())
}

#[test]
fn testRepositoryFindBy() {
    run(&TEST, "testRepositoryFindBy", |this| {
        assert_equals(array!["John", "Tim"], getUsernamesWithFindBy(this, &[])?);

        enableUserFilter(this, &[])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["Tim"], getUsernamesWithFindBy(this, &[])?);

        this.get("fc")?.call("disable", args!["testFilter"])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["John", "Tim"], getUsernamesWithFindBy(this, &[])?);
        Ok(())
    });
}

fn getUsernamesWithFindBy(this: &Case, _: &[Value]) -> R {
    let all = this
        .dm()
        .call("getRepository", args![USER])?
        .call("findBy", args![array! { "hits" => 10 }])?;

    let mut usernames = array![];
    for (_, user) in all.each()? {
        usernames.write(&[Step::Push], user.call("getUsername", &[])?)?;
    }

    sort(&mut usernames)?;

    Ok(usernames.clone())
}

#[test]
fn testRepositoryFindOneBy() {
    run(&TEST, "testRepositoryFindOneBy", |this| {
        assert_equals("John", getJohnsUsernameWithFindOneBy(this, &[])?);

        enableUserFilter(this, &[])?;
        this.dm().call("clear", &[])?;
        assert_equals(Value::Null, getJohnsUsernameWithFindOneBy(this, &[])?);

        this.get("fc")?.call("disable", args!["testFilter"])?;
        this.dm().call("clear", &[])?;
        assert_equals("John", getJohnsUsernameWithFindOneBy(this, &[])?);
        Ok(())
    });
}

fn getJohnsUsernameWithFindOneBy(this: &Case, _: &[Value]) -> R {
    let john = this.dm().call("getRepository", args![USER])?.call(
        "findOneBy",
        args![array! { "id" => this.get("ids")?.at("john")? }],
    )?;

    Ok(if !john.is_null() {
        john.call("getUsername", &[])?
    } else {
        Value::Null
    })
}

#[test]
fn testRepositoryFindAll() {
    run(&TEST, "testRepositoryFindAll", |this| {
        assert_equals(array!["John", "Tim"], getUsernamesWithFindAll(this, &[])?);

        enableUserFilter(this, &[])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["Tim"], getUsernamesWithFindAll(this, &[])?);

        this.get("fc")?.call("disable", args!["testFilter"])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["John", "Tim"], getUsernamesWithFindAll(this, &[])?);
        Ok(())
    });
}

fn getUsernamesWithFindAll(this: &Case, _: &[Value]) -> R {
    let all = this
        .dm()
        .call("getRepository", args![USER])?
        .call("findAll", &[])?;

    let mut usernames = array![];
    for (_, user) in all.each()? {
        usernames.write(&[Step::Push], user.call("getUsername", &[])?)?;
    }

    sort(&mut usernames)?;

    Ok(usernames.clone())
}

#[test]
fn testReferenceMany() {
    run(&TEST, "testReferenceMany", |this| {
        assert_equals(array!["groupA", "groupB"], getGroupsByReference(this, &[])?);

        enableGroupFilter(this, &[])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["groupA"], getGroupsByReference(this, &[])?);

        this.get("fc")?.call("disable", args!["testFilter"])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["groupA", "groupB"], getGroupsByReference(this, &[])?);
        Ok(())
    });
}

fn getGroupsByReference(this: &Case, _: &[Value]) -> R {
    let tim = this
        .dm()
        .call("getRepository", args![USER])?
        .call("find", args![this.get("ids")?.at("tim")?])?;

    let mut groupnames = array![];
    for (_, group) in tim.call("getGroups", &[])?.each()? {
        let result = (|| -> R<()> {
            groupnames.write(&[Step::Push], group.call("getName", &[])?)?;
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, DOCUMENT_NOT_FOUND_EXCEPTION) => {

                // Proxy object filtered
            }
            Err(thrown) => return Err(thrown),
        }
    }

    sort(&mut groupnames)?;

    Ok(groupnames.clone())
}

#[test]
fn testReferenceOne() {
    run(&TEST, "testReferenceOne", |this| {
        assert_equals("Timothy", getProfileByReference(this, &[])?);

        enableProfileFilter(this, &[])?;
        this.dm().call("clear", &[])?;
        assert_equals(Value::Null, getProfileByReference(this, &[])?);

        this.get("fc")?.call("disable", args!["testFilter"])?;
        this.dm().call("clear", &[])?;
        assert_equals("Timothy", getProfileByReference(this, &[])?);
        Ok(())
    });
}

fn getProfileByReference(this: &Case, _: &[Value]) -> R {
    let tim = this
        .dm()
        .call("getRepository", args![USER])?
        .call("find", args![this.get("ids")?.at("tim")?])?;

    let profile = tim.call("getProfile", &[])?;
    let result = (|| -> R<Option<Value>> {
        return Ok(Some(profile.call("getFirstname", &[])?));
        Ok(None)
    })();
    match result {
        Ok(Some(value)) => return Ok(value),
        Ok(None) => {}
        Err(thrown) if thrown_is(&thrown, DOCUMENT_NOT_FOUND_EXCEPTION) => {
            // Proxy object filtered
            return Ok(Value::Null);
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

#[test]
fn testDocumentManagerRef() {
    run(&TEST, "testDocumentManagerRef", |this| {
        assert_equals(
            array!["John", "Tim"],
            getUsernamesWithDocumentManager(this, &[])?,
        );

        enableUserFilter(this, &[])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["Tim"], getUsernamesWithDocumentManager(this, &[])?);

        this.get("fc")?.call("disable", args!["testFilter"])?;
        this.dm().call("clear", &[])?;
        assert_equals(
            array!["John", "Tim"],
            getUsernamesWithDocumentManager(this, &[])?,
        );
        Ok(())
    });
}

fn getUsernamesWithDocumentManager(this: &Case, _: &[Value]) -> R {
    let tim = this
        .dm()
        .call("getReference", args![USER, this.get("ids")?.at("tim")?])?;
    let john = this
        .dm()
        .call("getReference", args![USER, this.get("ids")?.at("john")?])?;

    let mut usernames = array![];

    let result = (|| -> R<()> {
        usernames.write(&[Step::Push], tim.call("getUsername", &[])?)?;
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(thrown) if thrown_is(&thrown, DOCUMENT_NOT_FOUND_EXCEPTION) => {

            // Proxy object filtered
        }
        Err(thrown) => return Err(thrown),
    }

    let result = (|| -> R<()> {
        usernames.write(&[Step::Push], john.call("getUsername", &[])?)?;
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(thrown) if thrown_is(&thrown, DOCUMENT_NOT_FOUND_EXCEPTION) => {

            // Proxy object filtered
        }
        Err(thrown) => return Err(thrown),
    }

    sort(&mut usernames)?;

    Ok(usernames.clone())
}

#[test]
fn testQuery() {
    run(&TEST, "testQuery", |this| {
        assert_equals(array!["John", "Tim"], getUsernamesWithQuery(this, &[])?);

        enableUserFilter(this, &[])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["Tim"], getUsernamesWithQuery(this, &[])?);

        this.get("fc")?.call("disable", args!["testFilter"])?;
        this.dm().call("clear", &[])?;
        assert_equals(array!["John", "Tim"], getUsernamesWithQuery(this, &[])?);
        Ok(())
    });
}

fn getUsernamesWithQuery(this: &Case, _: &[Value]) -> R {
    let qb = this.dm().call("createQueryBuilder", args![USER])?;
    let query = qb.call("getQuery", &[])?;
    let all = query.call("execute", &[])?;

    let mut usernames = array![];
    for (_, user) in all.each()? {
        usernames.write(&[Step::Push], user.call("getUsername", &[])?)?;
    }

    sort(&mut usernames)?;

    Ok(usernames.clone())
}

#[test]
fn testMultipleFiltersOnSameField() {
    run(&TEST, "testMultipleFiltersOnSameField", |this| {
        this.get("fc")?.call("enable", args!["testFilter"])?;
        let test_filter = this.get("fc")?.call("getFilter", args!["testFilter"])?;
        test_filter.call("setParameter", args!["class", USER])?;
        test_filter.call("setParameter", args!["field", "username"])?;
        test_filter.call("setParameter", args!["value", "Tim"])?;

        this.get("fc")?.call("enable", args!["testFilter2"])?;
        let test_filter2 = this.get("fc")?.call("getFilter", args!["testFilter2"])?;
        test_filter2.call("setParameter", args!["class", USER])?;
        test_filter2.call("setParameter", args!["field", "username"])?;
        test_filter2.call("setParameter", args!["value", "John"])?;

        // These two filters will merge and create a query that requires the
        // username to equal both "Tim" and "John", which is impossible for a
        // non-array, string field. No results should be returned.
        assert_empty(getUsernamesWithFindAll(this, &[])?);
        Ok(())
    });
}

#[test]
fn testFilterOnMatchStageUsingTextOperator() {
    run(&TEST, "testFilterOnMatchStageUsingTextOperator", |this| {
        this.dm()
            .call("getDocumentCollection", args![USER])?
            .call("createIndex", args![array! { "username" => "text" }])?;

        this.get("fc")?.call("enable", args!["testFilter"])?;
        let test_filter = this.get("fc")?.call("getFilter", args!["testFilter"])?;
        test_filter.call("setParameter", args!["class", USER])?;
        test_filter.call("setParameter", args!["field", "hits"])?;
        test_filter.call("setParameter", args!["value", 10])?;

        let builder = this
            .dm()
            .call("createAggregationBuilder", args![USER])?
            .call("match", &[])?
            .call("field", args!["username"])?
            .call("text", args!["John"])?;

        assert_count(
            1,
            builder.call("getAggregation", &[])?.call("execute", &[])?,
        );
        Ok(())
    });
}

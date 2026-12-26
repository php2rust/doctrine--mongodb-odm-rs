//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/QueryTest.php

use crate::php::{test_case as base, *};

const USER: &str = "Documents\\User";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const REGEX: &str = "MongoDB\\BSON\\Regex";
const CMS_COMMENT: &str = "Documents\\CmsComment";
const ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\Iterator";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const ARTICLE: &str = "Documents\\Article";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const ITERATOR_AGGREGATE: &str = "IteratorAggregate";
const GROUP: &str = "Documents\\Group";
const INDIRECTLY_REFERENCED_USER: &str = "Documents\\IndirectlyReferencedUser";
const REFERENCE_USER: &str = "Documents\\ReferenceUser";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\QueryTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("user", new(USER, &[])?)?;
    this.get("user")?.call("setUsername", args!["boo"])?;

    this.dm().call("persist", args![this.get("user")?])?;
    this.dm().call("flush", &[])?;
    Ok(Value::Null)
}

#[test]
fn testAddElemMatch() {
    run(&TEST, "testAddElemMatch", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["boo"])?;
        let phonenumber = new(PHONENUMBER, args!["6155139185"])?;
        user.call("addPhonenumber", args![phonenumber])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![USER])?;
        let embedded_qb = this.dm().call("createQueryBuilder", args![PHONENUMBER])?;

        qb.call("field", args!["phonenumbers"])?.call(
            "elemMatch",
            args![
                embedded_qb
                    .call("expr", &[])?
                    .call("field", args!["phonenumber"])?
                    .call("equals", args!["6155139185"])?
            ],
        )?;
        let query = qb.call("getQuery", &[])?;
        user = query.call("getSingleResult", &[])?;
        assert_not_null(&user);
        Ok(())
    });
}

#[test]
fn testAddElemMatchWithDeepFields() {
    run(&TEST, "testAddElemMatchWithDeepFields", |this| {
        let user1 = new(USER, &[])?;
        user1.call("setUsername", args!["ben"])?;

        let user2 = new(USER, &[])?;
        user2.call("setUsername", args!["boo"])?;
        let phonenumber = new(PHONENUMBER, args!["2125550123", user1])?;
        user2.call("addPhonenumber", args![phonenumber])?;

        this.dm().call("persist", args![user1])?;
        this.dm().call("persist", args![user2])?;
        this.dm().call("flush", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![USER])?;
        let embedded_qb = this.dm().call("createQueryBuilder", args![PHONENUMBER])?;

        qb.call("field", args!["phonenumbers"])?.call(
            "elemMatch",
            args![
                embedded_qb
                    .call("expr", &[])?
                    .call("field", args!["lastCalledBy.$id"])?
                    .call(
                        "equals",
                        args![new(OBJECT_ID, args![user1.call("getId", &[])?])?]
                    )?
            ],
        )?;
        let query = qb.call("getQuery", &[])?;
        let user = query.call("getSingleResult", &[])?;
        assert_not_null(&user);
        Ok(())
    });
}

#[test]
fn testAddNot() {
    run(&TEST, "testAddNot", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["boo"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![USER])?;
        qb.call("field", args!["username"])?.call(
            "not",
            args![qb.call("expr", &[])?.call("in", args![array!["boo"]])?],
        )?;
        let mut query = qb.call("getQuery", &[])?;
        user = query.call("getSingleResult", &[])?;
        assert_null(&user);

        qb.call("field", args!["username"])?.call(
            "not",
            args![qb.call("expr", &[])?.call("in", args![array!["1boo"]])?],
        )?;
        query = qb.call("getQuery", &[])?;
        user = query.call("getSingleResult", &[])?;
        assert_not_null(&user);
        Ok(())
    });
}

#[test]
fn testNotAllowsRegex() {
    run(&TEST, "testNotAllowsRegex", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["boo"])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let mut qb = this.dm().call("createQueryBuilder", args![USER])?;
        qb.call("field", args!["username"])?
            .call("not", args![new(REGEX, args!["Boo", "i"])?])?;
        let mut query = qb.call("getQuery", &[])?;
        user = query.call("getSingleResult", &[])?;
        assert_null(&user);

        qb = this.dm().call("createQueryBuilder", args![USER])?;
        qb.call("field", args!["username"])?
            .call("not", args![new(REGEX, args!["Boo"])?])?;
        query = qb.call("getQuery", &[])?;
        user = query.call("getSingleResult", &[])?;
        assert_not_null(&user);
        Ok(())
    });
}

#[test]
fn testDistinct() {
    run(&TEST, "testDistinct", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["distinct_test"])?;
        user.call("setCount", args![1])?;
        this.dm().call("persist", args![user])?;

        user = new(USER, &[])?;
        user.call("setUsername", args!["distinct_test"])?;
        user.call("setCount", args![1])?;
        this.dm().call("persist", args![user])?;

        user = new(USER, &[])?;
        user.call("setUsername", args!["distinct_test"])?;
        user.call("setCount", args![2])?;
        this.dm().call("persist", args![user])?;

        user = new(USER, &[])?;
        user.call("setUsername", args!["distinct_test"])?;
        user.call("setCount", args![3])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("distinct", args!["count"])?
            .call("field", args!["username"])?
            .call("equals", args!["distinct_test"])?;
        let q = qb.call("getQuery", &[])?;
        let mut results = q.call("execute", &[])?;
        assert_equals(array![1, 2, 3], &results);

        results = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("distinct", args!["count"])?
            .call("field", args!["username"])?
            .call("equals", args!["distinct_test"])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        assert_equals(array![1, 2, 3], &results);
        Ok(())
    });
}

#[test]
fn testDistinctWithDifferentDbName() {
    run(&TEST, "testDistinctWithDifferentDbName", |this| {
        let c1 = new(CMS_COMMENT, &[])?;
        c1.set("authorIp", "127.0.0.1")?;
        let c2 = new(CMS_COMMENT, &[])?;
        let c3 = new(CMS_COMMENT, &[])?;
        c3.set("authorIp", "192.168.0.1")?;
        c2.set("authorIp", c3.get("authorIp")?)?;
        this.dm().call("persist", args![c1])?;
        this.dm().call("persist", args![c2])?;
        this.dm().call("persist", args![c3])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let results = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![c1])?])?
            .call("distinct", args!["authorIp"])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        assert_equals(array!["127.0.0.1", "192.168.0.1"], &results);
        Ok(())
    });
}

#[test]
fn testFindQuery() {
    run(&TEST, "testFindQuery", |this| {
        let qb = this.dm().call("createQueryBuilder", args![USER])?.call(
            "where",
            args!["function() { return this.username == 'boo' }"],
        )?;
        let query = qb.call("getQuery", &[])?;
        let user = query.call("getSingleResult", &[])?;

        assert_instance_of(USER, &user);
        assert_equals("boo", user.call("getUsername", &[])?);
        Ok(())
    });
}

#[test]
fn testUpdateQuery() {
    run(&TEST, "testUpdateQuery", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateOne", &[])?
            .call("field", args!["username"])?
            .call("set", args!["crap"])?
            .call("equals", args!["boo"])?;
        let query = qb.call("getQuery", &[])?;
        let result = query.call("execute", &[])?;

        this.dm().call("refresh", args![this.get("user")?])?;
        assert_equals("crap", this.get("user")?.call("getUsername", &[])?);
        Ok(())
    });
}

#[test]
fn testUpsertUpdateQuery() {
    run(&TEST, "testUpsertUpdateQuery", |this| {
        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateOne", &[])?
            .call("upsert", args![true])?
            .call("field", args!["username"])?
            .call("set", args!["crap"])?
            .call("equals", args!["foo"])?;
        let mut query = qb.call("getQuery", &[])?;
        let result = query.call("execute", &[])?;

        qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("find", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["crap"])?;
        query = qb.call("getQuery", &[])?;
        let user = query.call("getSingleResult", &[])?;
        assert_not_null(&user);
        Ok(())
    });
}

#[test]
fn testMultipleUpdateQuery() {
    run(&TEST, "testMultipleUpdateQuery", |this| {
        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["multiple_test"])?;
        user.call("setCount", args![1])?;
        this.dm().call("persist", args![user])?;

        user = new(USER, &[])?;
        user.call("setUsername", args!["multiple_test"])?;
        user.call("setCount", args![1])?;
        this.dm().call("persist", args![user])?;

        user = new(USER, &[])?;
        user.call("setUsername", args!["multiple_test"])?;
        user.call("setCount", args![2])?;
        this.dm().call("persist", args![user])?;

        user = new(USER, &[])?;
        user.call("setUsername", args!["multiple_test"])?;
        user.call("setCount", args![3])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let mut qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateMany", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["multiple_test"])?
            .call("field", args!["username"])?
            .call("set", args!["foo"])?;
        let mut q = qb.call("getQuery", &[])?;
        let results = q.call("execute", &[])?;

        qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("find", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["foo"])?;
        q = qb.call("getQuery", &[])?;
        let result = q.call("execute", &[])?;
        assert_instance_of(ITERATOR, &result);
        let users = array_values(args![result.call("toArray", &[])?])?;

        assert_count(4, &users);
        Ok(())
    });
}

#[test]
fn testRemoveQuery() {
    run(&TEST, "testRemoveQuery", |this| {
        this.dm().call("remove", args![this.get("user")?])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
            // should invoke exception because $this->user doesn't exist anymore
            this.dm().call("refresh", args![this.get("user")?])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testIncUpdateQuery() {
    run(&TEST, "testIncUpdateQuery", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateOne", &[])?
            .call("field", args!["hits"])?
            .call("inc", args![5])?
            .call("field", args!["username"])?
            .call("equals", args!["boo"])?;
        let mut query = qb.call("getQuery", &[])?;
        query.call("execute", &[])?;
        query.call("execute", &[])?;

        qb.call("find", args![USER])?
            .call("hydrate", args![false])?;
        query = qb.call("getQuery", &[])?;
        let user = query.call("getSingleResult", &[])?;
        assert_equals(10, user.at("hits")?);
        Ok(())
    });
}

#[test]
fn testUnsetFieldUpdateQuery() {
    run(&TEST, "testUnsetFieldUpdateQuery", |this| {
        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("updateOne", &[])?
            .call("field", args!["hits"])?
            .call("unsetField", &[])?
            .call("field", args!["username"])?
            .call("equals", args!["boo"])?;
        let mut query = qb.call("getQuery", &[])?;
        let result = query.call("execute", &[])?;

        qb.call("find", args![USER])?
            .call("hydrate", args![false])?;
        query = qb.call("getQuery", &[])?;
        let user = query.call("getSingleResult", &[])?;
        assert_array_not_has_key("hits", &user);
        Ok(())
    });
}

#[test]
fn testUnsetField() {
    run(&TEST, "testUnsetField", |this| {
        let mut qb = this
            .dm()
            .call("createQueryBuilder", &[])?
            .call("updateOne", args![USER])?
            .call("field", args!["nullTest"])?
            .call("type", args!["null"])?
            .call("unsetField", &[])?;
        let mut query = qb.call("getQuery", &[])?;
        query.call("execute", &[])?;

        qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["nullTest"])?
            .call("type", args!["null"])?;
        query = qb.call("getQuery", &[])?;
        let user = query.call("getSingleResult", &[])?;
        assert_null(&user);
        Ok(())
    });
}

#[test]
fn testDateRange() {
    run(&TEST, "testDateRange", |this| {
        let article1 = new(ARTICLE, &[])?;
        article1.call("setTitle", args!["test"])?;
        article1.call("setBody", args!["test"])?;
        article1.call("setCreatedAt", args!["1985-09-01 00:00:00"])?;

        let article2 = new(ARTICLE, &[])?;
        article2.call("setTitle", args!["test"])?;
        article2.call("setBody", args!["test"])?;
        article2.call("setCreatedAt", args!["1985-09-02 00:00:00"])?;

        let article3 = new(ARTICLE, &[])?;
        article3.call("setTitle", args!["test"])?;
        article3.call("setBody", args!["test"])?;
        article3.call("setCreatedAt", args!["1985-09-03 00:00:00"])?;

        let article4 = new(ARTICLE, &[])?;
        article4.call("setTitle", args!["test"])?;
        article4.call("setBody", args!["test"])?;
        article4.call("setCreatedAt", args!["1985-09-04 00:00:00"])?;

        this.dm().call("persist", args![article1])?;
        this.dm().call("persist", args![article2])?;
        this.dm().call("persist", args![article3])?;
        this.dm().call("persist", args![article4])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![ARTICLE])?;
        qb.call("field", args!["createdAt"])?.call(
            "range",
            args![
                new(
                    UTC_DATE_TIME,
                    args![ops::mul(
                        &strtotime(args!["1985-09-01 01:00:00"])?,
                        &1000.to_value()
                    )?]
                )?,
                new(
                    UTC_DATE_TIME,
                    args![ops::mul(
                        &strtotime(args!["1985-09-04"])?,
                        &1000.to_value()
                    )?]
                )?
            ],
        )?;
        let query = qb.call("getQuery", &[])?;
        let result = query.call("execute", &[])?;
        assert_instance_of(ITERATOR, &result);
        let articles = array_values(args![result.call("toArray", &[])?])?;
        assert_count(2, &articles);
        assert_equals(
            "1985-09-02",
            articles
                .at(0)?
                .call("getCreatedAt", &[])?
                .call("format", args!["Y-m-d"])?,
        );
        assert_equals(
            "1985-09-03",
            articles
                .at(1)?
                .call("getCreatedAt", &[])?
                .call("format", args!["Y-m-d"])?,
        );
        Ok(())
    });
}

#[test]
fn testQueryIsIterable() {
    run(&TEST, "testQueryIsIterable", |this| {
        let mut article = new(ARTICLE, &[])?;
        article.call("setTitle", args!["test"])?;
        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        let qb = this.dm().call("createQueryBuilder", args![ARTICLE])?;
        let query = qb.call("getQuery", &[])?;
        assert_instance_of(ITERATOR_AGGREGATE, &query);
        for (_, item) in query.each()? {
            article = item;
            assert_equals(ARTICLE, get_class(args![article])?);
        }
        Ok(())
    });
}

#[test]
fn testQueryReferences() {
    run(&TEST, "testQueryReferences", |this| {
        let group = new(GROUP, args!["Test Group"])?;

        let user = new(USER, &[])?;
        user.call("setUsername", args!["cool"])?;
        user.call("addGroup", args![group])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["groups"])?
            .call("references", args![group])?;
        let query = qb.call("getQuery", &[])?;
        let user2 = query.call("getSingleResult", &[])?;
        assert_same(&user, &user2);
        Ok(())
    });
}

#[test]
fn testNestedQueryReference() {
    run(&TEST, "testNestedQueryReference", |this| {
        let referenced_user = new(USER, &[])?;
        referenced_user.call("setUsername", args!["boo"])?;
        let phonenumber = new(PHONENUMBER, args!["6155139185"])?;
        referenced_user.call("addPhonenumber", args![phonenumber])?;

        let indirectly_referenced_user = new(INDIRECTLY_REFERENCED_USER, &[])?;
        indirectly_referenced_user.set("user", &referenced_user)?;

        let mut user = new(REFERENCE_USER, &[])?;
        user.write(
            &[property_step("indirectlyReferencedUsers"), Step::Push],
            &indirectly_referenced_user,
        )?;

        this.dm().call("persist", args![referenced_user])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![REFERENCE_USER])?;

        let referenced_users_query = qb
            .call("field", args!["indirectlyReferencedUsers.user.id"])?
            .call(
                "equals",
                args![new(OBJECT_ID, args![referenced_user.call("getId", &[])?])?],
            )?
            .call("getQuery", &[])?;

        let referenced_users_iterator = referenced_users_query.call("execute", &[])?;

        let referenced_users = iterator_to_array(args![referenced_users_iterator, false])?;

        assert_count(1, &referenced_users);
        assert_same(&user, referenced_users.at(0)?);
        Ok(())
    });
}

#[test]
fn testQueryWhereIn() {
    run(&TEST, "testQueryWhereIn", |this| {
        let qb = this.dm().call("createQueryBuilder", args![USER])?;
        let choices = array!["a", "b"];
        qb.call("field", args!["username"])?
            .call("in", args![choices])?;
        let expected = array! { "username" => array! { "$in" => choices } };
        assert_same(&expected, qb.call("getQueryArray", &[])?);
        Ok(())
    });
}

#[test]
fn testQueryWhereInReferenceId() {
    run(&TEST, "testQueryWhereInReferenceId", |this| {
        let qb = this.dm().call("createQueryBuilder", args![USER])?;
        let choices = array![new(OBJECT_ID, &[])?, new(OBJECT_ID, &[])?];
        qb.call("field", args!["account.$id"])?
            .call("in", args![choices])?;
        let expected = array! { "account.$id" => array! { "$in" => choices } };
        assert_same(&expected, qb.call("getQueryArray", &[])?);
        assert_same(
            &expected,
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

#[test]
fn testQueryWhereOneValueOfCollection() {
    run(&TEST, "testQueryWhereOneValueOfCollection", |this| {
        let qb = this.dm().call("createQueryBuilder", args![ARTICLE])?;
        qb.call("field", args!["tags"])?
            .call("equals", args!["pet"])?;
        let expected = array! { "tags" => "pet" };
        assert_same(&expected, qb.call("getQueryArray", &[])?);
        assert_same(
            &expected,
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

// search for articles where tags exactly equal [pet, blue]
#[test]
fn testQueryWhereAllValuesOfCollection() {
    run(&TEST, "testQueryWhereAllValuesOfCollection", |this| {
        let qb = this.dm().call("createQueryBuilder", args![ARTICLE])?;
        qb.call("field", args!["tags"])?
            .call("equals", args![array!["pet", "blue"]])?;
        let expected = array! { "tags" => array!["pet", "blue"] };
        assert_same(&expected, qb.call("getQueryArray", &[])?);
        assert_same(
            &expected,
            qb.call("getQuery", &[])?.call("debug", args!["query"])?,
        );
        Ok(())
    });
}

#[test]
fn testPopFirst() {
    run(&TEST, "testPopFirst", |this| {
        let article = new(ARTICLE, &[])?;
        article.call("setTitle", args!["test"])?;
        article.call("setBody", args!["test"])?;
        article.call("setCreatedAt", args!["1985-09-01 00:00:00"])?;
        article.call("addTag", args![1])?;
        article.call("addTag", args![2])?;
        article.call("addTag", args![3])?;

        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        this.dm()
            .call("createQueryBuilder", args![ARTICLE])?
            .call("updateOne", &[])?
            .call("field", args!["id"])?
            .call("equals", args![article.call("getId", &[])?])?
            .call("field", args!["tags"])?
            .call("popFirst", &[])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("refresh", args![article])?;
        assert_same(array![2, 3], article.call("getTags", &[])?);
        Ok(())
    });
}

#[test]
fn testPopLast() {
    run(&TEST, "testPopLast", |this| {
        let article = new(ARTICLE, &[])?;
        article.call("setTitle", args!["test"])?;
        article.call("setBody", args!["test"])?;
        article.call("setCreatedAt", args!["1985-09-01 00:00:00"])?;
        article.call("addTag", args![1])?;
        article.call("addTag", args![2])?;
        article.call("addTag", args![3])?;

        this.dm().call("persist", args![article])?;
        this.dm().call("flush", &[])?;

        this.dm()
            .call("createQueryBuilder", args![ARTICLE])?
            .call("updateOne", &[])?
            .call("field", args!["id"])?
            .call("equals", args![article.call("getId", &[])?])?
            .call("field", args!["tags"])?
            .call("popLast", &[])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("refresh", args![article])?;
        assert_same(array![1, 2], article.call("getTags", &[])?);
        Ok(())
    });
}

// Checks that the query class runs a ReplaceOne operation internally
#[test]
fn testReplaceDocumentRunsReplaceOperation() {
    run(&TEST, "testReplaceDocumentRunsReplaceOperation", |this| {
        this.dm()
            .call("createQueryBuilder", args![ARTICLE])?
            .call("updateOne", &[])?
            .call("field", args!["id"])?
            .call("equals", args!["foo"])?
            .call("setNewObj", args![array! { "value" => "bar" }])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        Ok(())
    });
}

// Checks that the query class runs a ReplaceOne operation internally
#[test]
fn testReplaceMultipleCausesException() {
    run(&TEST, "testReplaceMultipleCausesException", |this| {
        expect_exception(INVALID_ARGUMENT_EXCEPTION).message(r#"Combining the "multiple" option without using an update operator as first operation in a query is not supported."#).thrown_by(|| {
this.dm().call("createQueryBuilder", args![ARTICLE])?.call("updateMany", &[])?.call("field", args!["id"])?.call("equals", args!["foo"])?.call("setNewObj", args![array! { "value" => "bar" }])?.call("getQuery", &[])?.call("execute", &[])?;
Ok(())
})?;
        Ok(())
    });
}

#[test]
fn testFindAndReplaceDocumentRunsFindAndReplaceOperation() {
    run(
        &TEST,
        "testFindAndReplaceDocumentRunsFindAndReplaceOperation",
        |this| {
            this.dm()
                .call("createQueryBuilder", args![ARTICLE])?
                .call("findAndUpdate", &[])?
                .call("field", args!["id"])?
                .call("equals", args!["foo"])?
                .call("setNewObj", args![array! { "value" => "bar" }])?
                .call("getQuery", &[])?
                .call("execute", &[])?;
            Ok(())
        },
    );
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Persisters/DocumentPersisterFilterTest.php

use crate::php::*;

const USER: &str = "Documents\\User";
const BLOG_POST: &str = "Documents\\BlogPost";
const COMMENT: &str = "Documents\\Comment";
const DATE_TIME: &str = "DateTime";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Persisters\\DocumentPersisterFilterTest",
    ..TestClass::BASE
};

#[test]
fn testAddFilterToPreparedQuery() {
    run(&TEST, "testAddFilterToPreparedQuery", |this| {
        let persister = this.uow().call("getDocumentPersister", args![USER])?;
        let filter_collection = this.dm().call("getFilterCollection", &[])?;

        filter_collection.call("enable", args!["testFilter"])?;
        let test_filter = filter_collection.call("getFilter", args!["testFilter"])?;
        test_filter.call("setParameter", args!["class", USER])?;
        test_filter.call("setParameter", args!["field", "username"])?;
        test_filter.call("setParameter", args!["value", "Tim"])?;

        let prepared_query = array! { "username" => "Toby" };

        let expected_criteria = array! { "$and" => array![array! { "username" => "Toby" }, array! { "username" => "Tim" }] };

        assert_same(
            &expected_criteria,
            persister.call("addFilterToPreparedQuery", args![prepared_query])?,
        );
        Ok(())
    });
}

#[test]
fn testFilterCrieriaShouldAndWithMappingCriteriaOwningSide() {
    run(
        &TEST,
        "testFilterCrieriaShouldAndWithMappingCriteriaOwningSide",
        |this| {
            let mut blog_post = new(BLOG_POST, args!["Roger"])?;
            blog_post.call(
                "addComment",
                args![new(
                    COMMENT,
                    args!["comment by normal user", new(DATE_TIME, &[])?, false]
                )?],
            )?;
            blog_post.call(
                "addComment",
                args![new(
                    COMMENT,
                    args!["comment by admin", new(DATE_TIME, &[])?, true]
                )?],
            )?;

            this.dm().call("persist", args![blog_post])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let filter_collection = this.dm().call("getFilterCollection", &[])?;

            filter_collection.call("enable", args!["testFilter"])?;
            let test_filter = filter_collection.call("getFilter", args!["testFilter"])?;
            test_filter.call("setParameter", args!["class", COMMENT])?;
            test_filter.call("setParameter", args!["field", "isByAdmin"])?;
            test_filter.call("setParameter", args!["value", false])?;

            blog_post = this
                .dm()
                .call("getRepository", args![BLOG_POST])?
                .call("find", args![blog_post.get("id")?])?;

            // Admin comments should be removed by the filter
            assert_count(1, blog_post.get("comments")?);

            // Admin comments should be removed by the filter, and user comments
            // should be removed by the mapping criteria.
            assert_empty(blog_post.get("adminComments")?);
            Ok(())
        },
    );
}

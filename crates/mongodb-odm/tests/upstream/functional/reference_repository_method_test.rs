//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReferenceRepositoryMethodTest.php

use crate::php::*;

const DATE_TIME: &str = "DateTime";
const BLOG_POST: &str = "Documents\\BlogPost";
const COMMENT: &str = "Documents\\Comment";
const USER: &str = "Documents\\User";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReferenceRepositoryMethodTest",
    ..TestClass::BASE
};

#[test]
fn testOneToOne() {
    run(&TEST, "testOneToOne", |this| {
        let mut date1 = new(DATE_TIME, &[])?;
        date1 = date1.call("setTimestamp", args![strtotime(args!["-20 seconds"])?])?;

        let mut date2 = new(DATE_TIME, &[])?;
        date2 = date2.call("setTimestamp", args![strtotime(args!["-10 seconds"])?])?;

        let mut blog_post = new(BLOG_POST, args!["Test"])?;
        blog_post.call(
            "addComment",
            args![new(COMMENT, args!["Comment 1", date1])?],
        )?;
        blog_post.call(
            "addComment",
            args![new(COMMENT, args!["Comment 2", date2])?],
        )?;
        this.dm().call("persist", args![blog_post])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        blog_post = this
            .dm()
            .call("createQueryBuilder", args![BLOG_POST])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_equals(
            "Comment 2",
            blog_post.get("repoComment")?.call("getText", &[])?,
        );
        assert_equals(
            "Comment 1",
            blog_post.get("repoComments")?.at(0)?.call("getText", &[])?,
        );
        assert_equals(
            "Comment 2",
            blog_post.get("repoComments")?.at(1)?.call("getText", &[])?,
        );
        Ok(())
    });
}

// Tests Bi-Directional Reference "one to many" with nullable=true flag
//
// @url http://docs.doctrine-project.org/projects/doctrine-mongodb-odm/en/latest/reference/bidirectional-references.html
#[test]
fn testOneToMany() {
    run(&TEST, "testOneToMany", |this| {
        let user = new(USER, &[])?;
        user.call("setUsername", args!["w00ting"])?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        let post1 = new(BLOG_POST, &[])?;
        post1.set("name", "post1")?;
        post1.call("setUser", args![user])?;

        let post2 = new(BLOG_POST, &[])?;
        post2.set("name", "post2")?;
        post2.call("setUser", args![user])?;

        let post3 = new(BLOG_POST, &[])?;
        post3.set("name", "post3")?;
        post3.call("setUser", args![user])?;

        this.dm().call("persist", args![post1])?;
        this.dm().call("persist", args![post2])?;
        this.dm().call("persist", args![post3])?;
        this.dm().call("flush", &[])?;

        post1.call("setUser", args![Value::Null])?;
        this.dm().call("flush", &[])?;

        assert_null(post1.get("user")?);
        Ok(())
    });
}

#[test]
fn testSetStrategy() {
    run(&TEST, "testSetStrategy", |this| {
        let repo = this.dm().call("getRepository", args![BLOG_POST])?;

        let mut blog_post = new(BLOG_POST, args!["Test"])?;

        blog_post.call(
            "addComment",
            args![new(COMMENT, args!["Comment", new(DATE_TIME, &[])?])?],
        )?;
        this.dm().call("persist", args![blog_post])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        blog_post = this
            .dm()
            .call("createQueryBuilder", args![BLOG_POST])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_equals(
            "Comment",
            blog_post
                .get("repoCommentsSet")?
                .at(0)?
                .call("getText", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testRepositoryMethodWithoutMappedBy() {
    run(&TEST, "testRepositoryMethodWithoutMappedBy", |this| {
        let mut blog_post = new(BLOG_POST, args!["Test"])?;

        blog_post.call(
            "addComment",
            args![new(COMMENT, args!["Comment", new(DATE_TIME, &[])?])?],
        )?;
        this.dm().call("persist", args![blog_post])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        blog_post = this
            .dm()
            .call("createQueryBuilder", args![BLOG_POST])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_count(1, blog_post.get("repoCommentsWithoutMappedBy")?);
        assert_equals(
            "Comment",
            blog_post
                .get("repoCommentsWithoutMappedBy")?
                .at(0)?
                .call("getText", &[])?,
        );
        Ok(())
    });
}

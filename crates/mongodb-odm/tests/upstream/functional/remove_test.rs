//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/RemoveTest.php

use crate::php::*;

const ACCOUNT: &str = "Documents\\Account";
const USER: &str = "Documents\\User";
const GROUP: &str = "Documents\\Group";
const DEVELOPER: &str = "Documents\\Developer";
const PROJECT: &str = "Documents\\Project";
const CMS_ARTICLE: &str = "Documents\\CmsArticle";
const CMS_COMMENT: &str = "Documents\\CmsComment";
const BLOG_POST: &str = "Documents\\BlogPost";
const COMMENT: &str = "Documents\\Comment";
const DATE_TIME: &str = "DateTime";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\RemoveTest",
    ..TestClass::BASE
};

#[test]
fn testRemove() {
    run(&TEST, "testRemove", |this| {
        let mut account = new(ACCOUNT, &[])?;
        account.call("setName", args!["Jon Test Account"])?;

        let mut user = new(USER, &[])?;
        user.call("setUsername", args!["jon"])?;
        user.call("setPassword", args!["changeme"])?;
        user.call("setAccount", args![account])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        this.dm().call("remove", args![user])?;
        this.dm().call("flush", &[])?;

        account = this
            .dm()
            .call("find", args![ACCOUNT, account.call("getId", &[])?])?;
        assert_null(&account);

        user = this
            .dm()
            .call("find", args![USER, user.call("getId", &[])?])?;
        assert_null(&user);
        Ok(())
    });
}

#[test]
fn testUnsetFromEmbeddedCollection() {
    run(&TEST, "testUnsetFromEmbeddedCollection", |this| {
        let user_repository = this.dm().call("getRepository", args![USER])?;

        let mut user = new(USER, &[])?;
        user.call("addGroup", args![new(GROUP, args!["group1"])?])?;
        user.call("addGroup", args![new(GROUP, args!["group2"])?])?;
        user.call("addGroup", args![new(GROUP, args!["group3"])?])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_count(3, user.call("getGroups", &[])?);

        user = user_repository.call("find", args![user.call("getId", &[])?])?;
        user.call("getGroups", &[])?.call("remove", args![0])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = user_repository.call("find", args![user.call("getId", &[])?])?;

        assert_count(2, user.call("getGroups", &[])?);
        Ok(())
    });
}

#[test]
fn testUnsetFromReferencedCollectionWithCascade() {
    run(
        &TEST,
        "testUnsetFromReferencedCollectionWithCascade",
        |this| {
            let developer_repository = this.dm().call("getRepository", args![DEVELOPER])?;
            let project_repository = this.dm().call("getRepository", args![PROJECT])?;

            // Developer owns the one-to-many relationship and cascades
            let mut developer = new(DEVELOPER, args!["developer"])?;
            let mut project1 = new(PROJECT, args!["project1"])?;
            let mut project2 = new(PROJECT, args!["project2"])?;

            developer
                .call("getProjects", &[])?
                .call("add", args![project1])?;
            developer
                .call("getProjects", &[])?
                .call("add", args![project2])?;

            this.dm().call("persist", args![developer])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            developer = developer_repository.call("find", args![developer.call("getId", &[])?])?;
            project1 = project_repository.call("find", args![project1.call("getId", &[])?])?;
            project2 = project_repository.call("find", args![project2.call("getId", &[])?])?;

            // Persist is cascaded
            assert_not_null(&developer);
            assert_count(2, developer.call("getProjects", &[])?);
            assert_not_null(&project1);
            assert_not_null(&project2);

            developer
                .call("getProjects", &[])?
                .call("remove", args![0])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            developer = developer_repository.call("find", args![developer.call("getId", &[])?])?;
            project1 = project_repository.call("find", args![project1.call("getId", &[])?])?;
            project2 = project_repository.call("find", args![project2.call("getId", &[])?])?;

            // Removing owner's reference does not cause referenced document to be removed
            assert_not_null(&developer);
            assert_count(1, developer.call("getProjects", &[])?);
            assert_not_null(&project1);
            assert_not_null(&project2);

            this.dm().call("remove", args![developer])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            developer = developer_repository.call("find", args![developer.call("getId", &[])?])?;
            project1 = project_repository.call("find", args![project1.call("getId", &[])?])?;
            project2 = project_repository.call("find", args![project2.call("getId", &[])?])?;

            // Remove cascades to referenced documents
            assert_null(&developer);
            assert_not_null(&project1);
            assert_null(&project2);
            Ok(())
        },
    );
}

#[test]
fn testUnsetFromReferencedCollectionWithoutCascade() {
    run(
        &TEST,
        "testUnsetFromReferencedCollectionWithoutCascade",
        |this| {
            let article_repository = this.dm().call("getRepository", args![CMS_ARTICLE])?;
            let comment_repository = this.dm().call("getRepository", args![CMS_COMMENT])?;

            // CmsArticle owns the one-to-many relationship but does not cascade
            let mut article = new(CMS_ARTICLE, &[])?;
            let mut comment1 = new(CMS_COMMENT, &[])?;
            let mut comment2 = new(CMS_COMMENT, &[])?;

            article.call("addComment", args![comment1])?;
            article.call("addComment", args![comment2])?;

            // Note: if we don't persist the CmsComments, CmsArticle's will create a
            // collection of two DBRefs with null $id values. Later on, this data is
            // used to initialize the PersistentCollection's mongoData property, and
            // leads to odd behavior (e.g. count is 2, but after unsetting the first
            // element, count becomes 0).
            this.dm().call("persist", args![article])?;
            this.dm().call("persist", args![comment1])?;
            this.dm().call("persist", args![comment2])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            article = article_repository.call("find", args![article.get("id")?])?;
            comment1 = comment_repository.call("find", args![comment1.get("id")?])?;
            comment2 = comment_repository.call("find", args![comment2.get("id")?])?;

            article.unset(&[property_step("comments"), at(0)])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            article = article_repository.call("find", args![article.get("id")?])?;
            comment1 = comment_repository.call("find", args![comment1.get("id")?])?;
            comment2 = comment_repository.call("find", args![comment2.get("id")?])?;

            // Removing reference on owner does not cause referenced document to be removed
            assert_not_null(&article);
            assert_count(1, article.get("comments")?);
            assert_not_null(&comment1);
            assert_not_null(&comment2);

            this.dm().call("remove", args![article])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            article = article_repository.call("find", args![article.get("id")?])?;
            comment1 = comment_repository.call("find", args![comment1.get("id")?])?;
            comment2 = comment_repository.call("find", args![comment2.get("id")?])?;

            // Remove does not cascade to referenced documents
            assert_null(&article);
            assert_not_null(&comment1);
            assert_not_null(&comment2);
            Ok(())
        },
    );
}

#[test]
fn testUnsetFromReferencedCollectionWithCascadeAndMappedBy() {
    run(
        &TEST,
        "testUnsetFromReferencedCollectionWithCascadeAndMappedBy",
        |this| {
            let blog_post_repository = this.dm().call("getRepository", args![BLOG_POST])?;
            let comment_repository = this.dm().call("getRepository", args![COMMENT])?;

            // CmsComment owns the one-to-many relationship, since BlogPost uses
            // mappedBy. Both sides cascade operations.
            let mut blog_post = new(BLOG_POST, &[])?;
            let mut comment1 = new(COMMENT, args!["comment1", new(DATE_TIME, &[])?])?;
            let mut comment2 = new(COMMENT, args!["comment2", new(DATE_TIME, &[])?])?;

            blog_post.call("addComment", args![comment1])?;
            blog_post.call("addComment", args![comment2])?;

            this.dm().call("persist", args![blog_post])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            blog_post = blog_post_repository.call("find", args![blog_post.get("id")?])?;
            comment1 = comment_repository.call("find", args![comment1.get("id")?])?;
            comment2 = comment_repository.call("find", args![comment2.get("id")?])?;

            // Persist is cascaded
            assert_not_null(&blog_post);
            assert_count(2, blog_post.get("comments")?);
            assert_not_null(&comment1);
            assert_not_null(&comment2);

            blog_post.unset(&[property_step("comments"), at(0)])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            blog_post = blog_post_repository.call("find", args![blog_post.get("id")?])?;
            comment1 = comment_repository.call("find", args![comment1.get("id")?])?;
            comment2 = comment_repository.call("find", args![comment2.get("id")?])?;

            // Non-owning side of mappedBy reference is immutable
            assert_not_null(&blog_post);
            assert_count(2, blog_post.get("comments")?);
            assert_not_null(&comment1);
            assert_not_null(&comment2);

            this.dm().call("remove", args![blog_post])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            blog_post = blog_post_repository.call("find", args![blog_post.get("id")?])?;
            comment1 = comment_repository.call("find", args![comment1.get("id")?])?;
            comment2 = comment_repository.call("find", args![comment2.get("id")?])?;

            // Remove cascades to referenced documents
            assert_null(&blog_post);
            assert_null(&comment1);
            assert_null(&comment2);
            Ok(())
        },
    );
}

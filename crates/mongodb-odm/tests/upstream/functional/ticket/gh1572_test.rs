//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1572Test.php

use crate::php::*;

const GH1572_BLOG: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1572Blog";
const GH1572_POST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1572Post";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const GH1572_POST_REPOSITORY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1572PostRepository";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";

/// The classes of the file.
pub fn declare() {
    class(GH1572_BLOG)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("allPosts").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: GH1572_POST, mappedBy: "blog" }))
        .property(property("latestPosts").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: GH1572_POST, mappedBy: "blog", sort: array! { "id" => "asc" }, limit: 2 }))
        .property(property("latestPostsRepositoryMethod").default(array![])
            .attribute("ReferenceMany", named! { targetDocument: GH1572_POST, repositoryMethod: "getPostsForBlog" }))
        .declare();
    class(GH1572_POST)
        .attribute(
            "Document",
            named! { repositoryClass: GH1572_POST_REPOSITORY },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("blog").attribute("ReferenceOne", named! { targetDocument: GH1572_BLOG }),
        )
        .method("__construct", |this, a| {
            let mut blog = param(a, 0);
            this.set("blog", &blog)?;
            blog.write(&[property_step("allPosts"), Step::Push], &this)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH1572_POST_REPOSITORY)
        .extends(DOCUMENT_REPOSITORY)
        .method("getPostsForBlog", |this, a| {
            let blog = param(a, 0);
            this.call("createQueryBuilder", &[])?
                .call("field", args!["blog"])?
                .call("references", args![blog])?
                .call("getQuery", &[])?
                .call("getIterator", &[])
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1572Test",
    ..TestClass::BASE
};

#[test]
fn testPersistentCollectionCount() {
    run(&TEST, "testPersistentCollectionCount", |this| {
        let blog = new(GH1572_BLOG, &[])?;
        this.dm().call("persist", args![blog])?;

        this.dm()
            .call("persist", args![new(GH1572_POST, args![blog])?])?;
        this.dm()
            .call("persist", args![new(GH1572_POST, args![blog])?])?;
        this.dm()
            .call("persist", args![new(GH1572_POST, args![blog])?])?;
        this.dm()
            .call("persist", args![new(GH1572_POST, args![blog])?])?;

        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![blog])?;

        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, blog.get("allPosts")?);
        assert_false(blog.get("allPosts")?.call("isInitialized", &[])?);
        assert_count(4, blog.get("allPosts")?);
        assert_true(blog.get("allPosts")?.call("isInitialized", &[])?);

        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, blog.get("latestPosts")?);
        assert_false(blog.get("latestPosts")?.call("isInitialized", &[])?);
        assert_count(2, blog.get("latestPosts")?);
        assert_true(blog.get("latestPosts")?.call("isInitialized", &[])?);

        assert_instance_of(
            PERSISTENT_COLLECTION_INTERFACE,
            blog.get("latestPostsRepositoryMethod")?,
        );
        assert_false(
            blog.get("latestPostsRepositoryMethod")?
                .call("isInitialized", &[])?,
        );
        assert_count(4, blog.get("latestPostsRepositoryMethod")?);
        assert_true(
            blog.get("latestPostsRepositoryMethod")?
                .call("isInitialized", &[])?,
        );
        Ok(())
    });
}

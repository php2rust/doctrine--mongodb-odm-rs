//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH921Test.php

use crate::php::*;

const GH921_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH921User";
const GH921_POST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH921Post";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH921_USER)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("posts")
                .private()
                .attribute("ReferenceMany", named! { targetDocument: GH921_POST }),
        )
        .method("__construct", |this, _| {
            this.set("posts", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("addPost", |this, a| {
            let post = param(a, 0);
            this.clone()
                .write(&[property_step("posts"), Step::Push], &post)?;
            Ok(Value::Null)
        })
        .method("getPosts", |this, _| this.get("posts"))
        .declare();
    class(GH921_POST)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH921Test",
    ..TestClass::BASE
};

#[test]
fn testPersistentCollectionCountAndIterationShouldBeConsistent() {
    run(
        &TEST,
        "testPersistentCollectionCountAndIterationShouldBeConsistent",
        |this| {
            let mut user = new(GH921_USER, &[])?;
            user.call("setName", args!["smith"])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getRepository", args![GH921_USER])?
                .call("findOneBy", args![array! { "name" => "smith" }])?;

            let post_a = new(GH921_POST, &[])?;
            user.call("addPost", args![post_a])?;

            this.dm().call("persist", args![post_a])?;
            this.dm().call("flush", &[])?;

            let mut posts = user.call("getPosts", &[])?;
            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &posts);
            assert_false(posts.call("isDirty", &[])?);
            assert_true(posts.call("isInitialized", &[])?);
            assert_count(1, &posts);
            assert_count(1, posts.call("toArray", &[])?);

            this.dm().call("refresh", args![user])?;

            posts = user.call("getPosts", &[])?;
            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &posts);
            assert_false(posts.call("isDirty", &[])?);
            assert_false(posts.call("isInitialized", &[])?);
            assert_count(1, &posts);
            assert_count(1, posts.call("toArray", &[])?);

            this.dm().call("refresh", args![user])?;

            let post_b = new(GH921_POST, &[])?;
            user.call("addPost", args![post_b])?;
            this.dm().call("persist", args![post_b])?;

            posts = user.call("getPosts", &[])?;
            assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &posts);
            assert_true(posts.call("isDirty", &[])?);
            assert_false(posts.call("isInitialized", &[])?);
            assert_count(2, &posts);
            assert_count(2, posts.call("toArray", &[])?);

            posts.call("initialize", &[])?;

            assert_true(posts.call("isDirty", &[])?);
            assert_count(2, &posts);
            assert_count(2, posts.call("toArray", &[])?);
            Ok(())
        },
    );
}

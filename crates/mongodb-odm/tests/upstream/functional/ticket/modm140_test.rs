//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM140Test.php

use crate::php::*;

const CATEGORY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Category";
const POST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Post";
const POST_VERSION: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\PostVersion";
const COMMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Comment";
const EMBEDDED_TEST_LEVEL0: &str = "Documents\\Functional\\EmbeddedTestLevel0";
const EMBEDDED_TEST_LEVEL1: &str = "Documents\\Functional\\EmbeddedTestLevel1";
const EMBEDDED_TEST_LEVEL2: &str = "Documents\\Functional\\EmbeddedTestLevel2";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(CATEGORY)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("posts").attribute("EmbedMany", named! { targetDocument: POST }))
        .method("__construct", |this, _| {
            this.set("posts", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(POST)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("versions").attribute("EmbedMany", named! { targetDocument: POST_VERSION }),
        )
        .property(
            property("comments").attribute("ReferenceMany", named! { targetDocument: COMMENT }),
        )
        .method("__construct", |this, _| {
            this.set("versions", new(ARRAY_COLLECTION, &[])?)?;
            this.set("comments", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(POST_VERSION)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(COMMENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("content").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM140Test",
    ..TestClass::BASE
};

#[test]
fn testInsertingNestedEmbeddedCollections() {
    run(&TEST, "testInsertingNestedEmbeddedCollections", |this| {
        let mut category = new(CATEGORY, &[])?;
        category.set("name", "My Category")?;

        let post1 = new(POST, &[])?;
        post1
            .get("versions")?
            .call("add", args![new(POST_VERSION, args!["P1V1"])?])?;
        post1
            .get("versions")?
            .call("add", args![new(POST_VERSION, args!["P1V2"])?])?;

        category.get("posts")?.call("add", args![post1])?;

        this.dm().call("persist", args![category])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        category = this
            .dm()
            .call("getRepository", args![CATEGORY])?
            .call("findOneBy", args![array! { "name" => "My Category" }])?;
        let post2 = new(POST, &[])?;
        post2
            .get("versions")?
            .call("add", args![new(POST_VERSION, args!["P2V1"])?])?;
        post2
            .get("versions")?
            .call("add", args![new(POST_VERSION, args!["P2V2"])?])?;
        category.get("posts")?.call("add", args![post2])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        category = this
            .dm()
            .call("getRepository", args![CATEGORY])?
            .call("findOneBy", args![array! { "name" => "My Category" }])?;

        // Should be: 1 Category, 2 Post, 2 PostVersion in each Post
        assert_equals(2, category.get("posts")?.call("count", &[])?);
        assert_equals(
            2,
            category
                .get("posts")?
                .call("get", args![0])?
                .get("versions")?
                .call("count", &[])?,
        );
        assert_equals(
            2,
            category
                .get("posts")?
                .call("get", args![1])?
                .get("versions")?
                .call("count", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testInsertingEmbeddedCollectionWithRefMany() {
    run(
        &TEST,
        "testInsertingEmbeddedCollectionWithRefMany",
        |this| {
            let comment = new(COMMENT, &[])?;

            let mut post = new(POST, &[])?;
            post.write(&[property_step("comments"), Step::Push], &comment)?;

            let mut category = new(CATEGORY, &[])?;
            category.set("name", "My Category")?;
            category.get("posts")?.call("add", args![post])?;

            this.dm().call("persist", args![comment])?;
            this.dm().call("persist", args![post])?;
            this.dm().call("persist", args![category])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            category = this
                .dm()
                .call("getRepository", args![CATEGORY])?
                .call("findOneBy", args![array! { "name" => "My Category" }])?;
            assert_equals(1, category.get("posts")?.call("count", &[])?);
            assert_equals(
                1,
                category
                    .get("posts")?
                    .call("get", args![0])?
                    .get("comments")?
                    .call("count", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testAddingAnotherEmbeddedDocument() {
    run(&TEST, "testAddingAnotherEmbeddedDocument", |this| {
        let mut test = new(EMBEDDED_TEST_LEVEL0, &[])?;
        test.set("name", "test")?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("getRepository", args![EMBEDDED_TEST_LEVEL0])?
            .call("findOneBy", args![array! { "name" => "test" }])?;
        assert_instance_of(EMBEDDED_TEST_LEVEL0, &test);

        let mut level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1.set("name", "test level 1 #1")?;

        let mut level2 = new(EMBEDDED_TEST_LEVEL2, &[])?;
        level2.set("name", "test level 2 #1 in level 1 #1")?;
        level1.write(&[property_step("level2"), Step::Push], &level2)?;

        level2 = new(EMBEDDED_TEST_LEVEL2, &[])?;
        level2.set("name", "test level 2 #2 in level 1 #1")?;
        level1.write(&[property_step("level2"), Step::Push], &level2)?;

        test.write(&[property_step("level1"), Step::Push], &level1)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("getRepository", args![EMBEDDED_TEST_LEVEL0])?
            .call("findOneBy", args![array! { "name" => "test" }])?;
        assert_count(1, test.get("level1")?);
        assert_count(2, test.get("level1")?.at(0)?.get("level2")?);

        level1 = new(EMBEDDED_TEST_LEVEL1, &[])?;
        level1.set("name", "test level 1 #2")?;

        level2 = new(EMBEDDED_TEST_LEVEL2, &[])?;
        level2.set("name", "test level 2 #1 in level 1 #2")?;
        level1.write(&[property_step("level2"), Step::Push], &level2)?;

        level2 = new(EMBEDDED_TEST_LEVEL2, &[])?;
        level2.set("name", "test level 2 #2 in level 1 #2")?;
        level1.write(&[property_step("level2"), Step::Push], &level2)?;

        test.write(&[property_step("level1"), Step::Push], &level1)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        test = this
            .dm()
            .call("getRepository", args![EMBEDDED_TEST_LEVEL0])?
            .call("findOneBy", args![array! { "name" => "test" }])?;
        assert_count(2, test.get("level1")?);
        assert_count(2, test.get("level1")?.at(0)?.get("level2")?);
        assert_count(2, test.get("level1")?.at(1)?.get("level2")?);
        Ok(())
    });
}

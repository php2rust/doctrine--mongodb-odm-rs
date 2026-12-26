//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH597Test.php

use crate::php::*;

const GH597_POST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH597Post";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const GH597_COMMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH597Comment";
const GH597_REFERENCE_MANY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH597ReferenceMany";

/// The classes of the file.
pub fn declare() {
    class(GH597_POST)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("comments").attribute("EmbedMany", named! { targetDocument: GH597_COMMENT }),
        )
        .property(property("referenceMany").attribute(
            "ReferenceMany",
            named! { targetDocument: GH597_REFERENCE_MANY, storeAs: "id" },
        ))
        .method("__construct", |this, _| {
            this.set("comments", new(ARRAY_COLLECTION, &[])?)?;
            this.set("referenceMany", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getComments", |this, _| this.get("comments"))
        .method("getReferenceMany", |this, _| this.get("referenceMany"))
        .declare();
    class(GH597_COMMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("comment").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let comment = param(a, 0);
            this.set("comment", &comment)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH597_REFERENCE_MANY)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("field").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let field = param(a, 0);
            this.set("field", &field)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH597Test",
    ..TestClass::BASE
};

#[test]
fn testEmbedManyGetsUnset() {
    run(&TEST, "testEmbedManyGetsUnset", |this| {
        let mut post = new(GH597_POST, &[])?;
        this.dm().call("persist", args![post])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // default behavior on inserts already leaves out embedded documents
        let mut expected_document =
            array! { "_id" => new(OBJECT_ID, args![post.call("getId", &[])?])? };
        assertPostDocument(this, args![expected_document, post])?;

        // fill documents with comments
        post = this
            .dm()
            .call("find", args![GH597_POST, post.call("getId", &[])?])?;
        post.set(
            "comments",
            new(
                ARRAY_COLLECTION,
                args![array![
                    new(GH597_COMMENT, args!["Comment 1"])?,
                    new(GH597_COMMENT, args!["Comment 2"])?,
                    new(GH597_COMMENT, args!["Comment 3"])?
                ]],
            )?,
        )?;
        this.dm().call("persist", args![post])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        expected_document = array! { "_id" => new(OBJECT_ID, args![post.call("getId", &[])?])?, "comments" => array![array! { "comment" => "Comment 1" }, array! { "comment" => "Comment 2" }, array! { "comment" => "Comment 3" }] };
        assertPostDocument(this, args![expected_document, post])?;

        // trigger update
        post = this
            .dm()
            .call("find", args![GH597_POST, post.call("getId", &[])?])?;
        assert_count(3, post.call("getComments", &[])?);
        post.set("comments", Value::Null)?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        post = this
            .dm()
            .call("find", args![GH597_POST, post.call("getId", &[])?])?;
        assert_empty(post.call("getComments", &[])?);

        // make sure embedded documents got unset
        expected_document = array! { "_id" => new(OBJECT_ID, args![post.call("getId", &[])?])? };
        assertPostDocument(this, args![expected_document, post])?;
        Ok(())
    });
}

#[test]
fn testReferenceManyGetsUnset() {
    run(&TEST, "testReferenceManyGetsUnset", |this| {
        let mut post = new(GH597_POST, &[])?;
        this.dm().call("persist", args![post])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // default behavior on inserts already leaves out referenced documents
        let mut expected_document =
            array! { "_id" => new(OBJECT_ID, args![post.call("getId", &[])?])? };
        assertPostDocument(this, args![expected_document, post])?;

        // associate post with many GH597ReferenceMany documents
        post = this
            .dm()
            .call("find", args![GH597_POST, post.call("getId", &[])?])?;

        let reference_many1 = new(GH597_REFERENCE_MANY, args!["one"])?;
        this.dm().call("persist", args![reference_many1])?;
        let reference_many2 = new(GH597_REFERENCE_MANY, args!["two"])?;
        this.dm().call("persist", args![reference_many2])?;

        post.set(
            "referenceMany",
            new(
                ARRAY_COLLECTION,
                args![array![reference_many1, reference_many2]],
            )?,
        )?;
        this.dm().call("persist", args![post])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        expected_document = array! { "_id" => new(OBJECT_ID, args![post.call("getId", &[])?])?, "referenceMany" => array![new(OBJECT_ID, args![reference_many1.call("getId", &[])?])?, new(OBJECT_ID, args![reference_many2.call("getId", &[])?])?] };
        assertPostDocument(this, args![expected_document, post])?;

        // trigger update
        post = this
            .dm()
            .call("find", args![GH597_POST, post.call("getId", &[])?])?;
        assert_count(2, post.call("getReferenceMany", &[])?);
        post.set("referenceMany", Value::Null)?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        post = this
            .dm()
            .call("find", args![GH597_POST, post.call("getId", &[])?])?;
        assert_empty(post.call("getReferenceMany", &[])?);

        // make sure reference-many documents got unset
        expected_document = array! { "_id" => new(OBJECT_ID, args![post.call("getId", &[])?])? };
        assertPostDocument(this, args![expected_document, post])?;
        Ok(())
    });
}

fn assertPostDocument(this: &Case, a: &[Value]) -> R {
    let expected = param(a, 0);
    let post = param(a, 1);
    let collection = this.dm().call("getDocumentCollection", args![GH597_POST])?;
    let document = collection.call(
        "findOne",
        args![array! { "_id" => new(OBJECT_ID, args![post.call("getId", &[])?])? }],
    )?;
    assert_equals(&expected, &document);
    Ok(Value::Null)
}

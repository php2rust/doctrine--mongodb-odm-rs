//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH611Test.php

use crate::php::*;

const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const GH611_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH611Document";
const GH611_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH611EmbeddedDocument";

/// The classes of the file.
pub fn declare() {
    class(GH611_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embedded").attribute(
            "EmbedOne",
            named! { targetDocument: GH611_EMBEDDED_DOCUMENT },
        ))
        .declare();
    class(GH611_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Field", named! { r#type: "int" }))
        .property(property("name").attribute("Field", named! { name: "n", r#type: "string" }))
        .method("__construct", |this, a| {
            let id = param(a, 0);
            let name = param(a, 1);
            this.set("id", &id)?;
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH611Test",
    ..TestClass::BASE
};

#[test]
fn testPreparationofEmbeddedDocumentValues() {
    run(&TEST, "testPreparationofEmbeddedDocumentValues", |this| {
        let document_id = text(&new(OBJECT_ID, &[])?).to_value();

        let mut document = new(GH611_DOCUMENT, &[])?;
        document.set("id", &document_id)?;
        document.set("embedded", new(GH611_EMBEDDED_DOCUMENT, args![1, "a"])?)?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this.dm().call("find", args![GH611_DOCUMENT, document_id])?;

        assert_same(&document_id, document.get("id")?);
        assert_same(1, document.get("embedded")?.get("id")?);
        assert_same("a", document.get("embedded")?.get("name")?);

        // Update the embedded document's ID field via change tracking
        document.get("embedded")?.set("id", 2)?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this.dm().call("find", args![GH611_DOCUMENT, document_id])?;

        assert_same(&document_id, document.get("id")?);
        assert_same(2, document.get("embedded")?.get("id")?);

        // Update the entire embedded document via change tracking
        document.set("embedded", new(GH611_EMBEDDED_DOCUMENT, args![3, "b"])?)?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this.dm().call("find", args![GH611_DOCUMENT, document_id])?;

        assert_same(&document_id, document.get("id")?);
        assert_same(3, document.get("embedded")?.get("id")?);
        assert_same("b", document.get("embedded")?.get("name")?);

        // Update the embedded document's ID field via query builder
        let mut query = this
            .dm()
            .call("createQueryBuilder", args![GH611_DOCUMENT])?
            .call("updateOne", &[])?
            .call("field", args!["id"])?
            .call("equals", args![document_id])?
            .call("field", args!["embedded._id"])?
            .call("exists", args![false])?
            .call("field", args!["embedded.id"])?
            .call("set", args![4])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("clear", &[])?;

        document = this.dm().call("find", args![GH611_DOCUMENT, document_id])?;

        assert_same(&document_id, document.get("id")?);
        assert_same(4, document.get("embedded")?.get("id")?);
        assert_same("b", document.get("embedded")?.get("name")?);

        // Update the entire embedded document with an array via query builder
        query = this
            .dm()
            .call("createQueryBuilder", args![GH611_DOCUMENT])?
            .call("updateOne", &[])?
            .call("field", args!["id"])?
            .call("equals", args![document_id])?
            .call("field", args!["embedded._id"])?
            .call("exists", args![false])?
            .call("field", args!["embedded"])?
            .call("set", args![array! { "id" => 5, "n" => "c" }])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("clear", &[])?;

        document = this.dm().call("find", args![GH611_DOCUMENT, document_id])?;

        assert_same(&document_id, document.get("id")?);
        assert_same(5, document.get("embedded")?.get("id")?);
        assert_same("c", document.get("embedded")?.get("name")?);

        // Update the entire embedded document with an unmapped object via query builder
        query = this
            .dm()
            .call("createQueryBuilder", args![GH611_DOCUMENT])?
            .call("updateOne", &[])?
            .call("field", args!["id"])?
            .call("equals", args![document_id])?
            .call("field", args!["embedded._id"])?
            .call("exists", args![false])?
            .call("field", args!["embedded"])?
            .call("set", args![cast_object(array! { "id" => 6, "n" => "d" })])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("clear", &[])?;

        document = this.dm().call("find", args![GH611_DOCUMENT, document_id])?;

        assert_same(&document_id, document.get("id")?);
        assert_same(6, document.get("embedded")?.get("id")?);
        assert_same("d", document.get("embedded")?.get("name")?);

        // Update the entire embedded document with a mapped object via query builder
        query = this
            .dm()
            .call("createQueryBuilder", args![GH611_DOCUMENT])?
            .call("updateOne", &[])?
            .call("field", args!["id"])?
            .call("equals", args![document_id])?
            .call("field", args!["embedded._id"])?
            .call("exists", args![false])?
            .call("field", args!["embedded"])?
            .call("set", args![new(GH611_EMBEDDED_DOCUMENT, args![7, "e"])?])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        this.dm().call("clear", &[])?;

        document = this.dm().call("find", args![GH611_DOCUMENT, document_id])?;

        assert_same(&document_id, document.get("id")?);
        assert_same(7, document.get("embedded")?.get("id")?);
        assert_same("e", document.get("embedded")?.get("name")?);
        Ok(())
    });
}

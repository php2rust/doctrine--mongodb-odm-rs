//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH453Test.php

use crate::php::*;

const GH453_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH453Document";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const GH453_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH453EmbeddedDocument";
const GH453_REFERENCED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH453ReferencedDocument";

/// The classes of the file.
pub fn declare() {
    class(GH453_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("hash").attribute("Field", named! { r#type: "hash" }))
        .property(property("colPush").attribute("Field", named! { r#type: "collection" }))
        .property(property("colSet").attribute("Field", named! { r#type: "collection" }))
        .property(property("embedManyPush").attribute("EmbedMany", named! { strategy: "pushAll" }))
        .property(property("embedManySet").attribute("EmbedMany", named! { strategy: "set" }))
        .property(
            property("embedManySetArray").attribute("EmbedMany", named! { strategy: "setArray" }),
        )
        .property(
            property("embedManyAddToSet").attribute("EmbedMany", named! { strategy: "addToSet" }),
        )
        .property(
            property("referenceManyPush")
                .attribute("ReferenceMany", named! { strategy: "pushAll" }),
        )
        .property(
            property("referenceManySet").attribute("ReferenceMany", named! { strategy: "set" }),
        )
        .property(
            property("referenceManySetArray")
                .attribute("ReferenceMany", named! { strategy: "setArray" }),
        )
        .property(
            property("referenceManyAddToSet")
                .attribute("ReferenceMany", named! { strategy: "addToSet" }),
        )
        .declare();
    class(GH453_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(GH453_REFERENCED_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH453Test",
    ..TestClass::BASE
};

#[test]
fn testHashWithStringKeys() {
    run(&TEST, "testHashWithStringKeys", |this| {
        let mut hash = array! { "a" => "x", "b" => "y", "c" => "z" };

        let mut doc = new(GH453_DOCUMENT, &[])?;
        doc.set("hash", &hash)?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assertBsonObjectAndValue(this, args![hash, doc.get("id")?, "hash"])?;

        // Check that the value is hydrated properly
        doc = this
            .dm()
            .call("find", args![get_class(args![doc])?, doc.get("id")?])?;

        assert_same(&hash, doc.get("hash")?);

        this.dm().call("clear", &[])?;

        // Check that the value is changed properly
        hash.unset(&[at("b")])?;
        doc = this.dm().call("merge", args![doc])?;
        doc.set("hash", &hash)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assertBsonObjectAndValue(this, args![hash, doc.get("id")?, "hash"])?;
        Ok(())
    });
}

#[test]
fn testHashWithNumericKeys() {
    run(&TEST, "testHashWithNumericKeys", |this| {
        let mut hash = array! { 0 => "x", 1 => "y", 2 => "z" };

        let mut doc = new(GH453_DOCUMENT, &[])?;
        doc.set("hash", &hash)?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assertBsonObjectAndValue(this, args![hash, doc.get("id")?, "hash"])?;

        // Check that the value is hydrated properly
        doc = this
            .dm()
            .call("find", args![get_class(args![doc])?, doc.get("id")?])?;

        assert_same(&hash, doc.get("hash")?);

        this.dm().call("clear", &[])?;

        // Check that the value is changed properly
        hash.unset(&[at(1)])?;
        doc = this.dm().call("merge", args![doc])?;
        doc.set("hash", &hash)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assertBsonObjectAndValue(this, args![hash, doc.get("id")?, "hash"])?;
        Ok(())
    });
}

#[test]
fn testCollection() {
    run(&TEST, "testCollection", |this| {
        let mut col = array!["x", "y", "z"];

        let mut doc = new(GH453_DOCUMENT, &[])?;
        doc.set("colPush", &col)?;
        doc.set("colSet", &col)?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assertBsonArrayAndValue(this, args![col, doc.get("id")?, "colPush"])?;
        assertBsonArrayAndValue(this, args![col, doc.get("id")?, "colSet"])?;

        // Check that the value is hydrated properly
        doc = this
            .dm()
            .call("find", args![get_class(args![doc])?, doc.get("id")?])?;

        assert_same(&col, doc.get("colPush")?);
        assert_same(&col, doc.get("colSet")?);

        this.dm().call("clear", &[])?;

        // Check that the value is changed properly
        col.unset(&[at(1)])?;
        doc = this.dm().call("merge", args![doc])?;
        doc.set("colPush", &col)?;
        doc.set("colSet", &col)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assertBsonArrayAndValue(this, args![col, doc.get("id")?, "colPush"])?;
        assertBsonArrayAndValue(this, args![col, doc.get("id")?, "colSet"])?;
        Ok(())
    });
}

#[test]
fn testEmbedMany() {
    run(&TEST, "testEmbedMany", |this| {
        let mut col_push = new(
            ARRAY_COLLECTION,
            args![array![
                new(GH453_EMBEDDED_DOCUMENT, &[])?,
                new(GH453_EMBEDDED_DOCUMENT, &[])?,
                new(GH453_EMBEDDED_DOCUMENT, &[])?
            ]],
        )?;
        let mut col_set = col_push.call(
            "map",
            args![closure(|a| {
                let v = param(a, 0);
                clone_object(&v)
            })],
        )?;
        let mut col_set_array = col_push.call(
            "map",
            args![closure(|a| {
                let v = param(a, 0);
                clone_object(&v)
            })],
        )?;
        let mut col_add_to_set = col_push.call(
            "map",
            args![closure(|a| {
                let v = param(a, 0);
                clone_object(&v)
            })],
        )?;

        let mut doc = new(GH453_DOCUMENT, &[])?;
        doc.set("embedManyPush", &col_push)?;
        doc.set("embedManySet", &col_set)?;
        doc.set("embedManySetArray", &col_set_array)?;
        doc.set("embedManyAddToSet", &col_add_to_set)?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // No need to assert the value of the embedded document structure
        assertBsonArray(this, args![doc.get("id")?, "embedManyPush"])?;
        assertBsonArray(this, args![doc.get("id")?, "embedManySet"])?;
        assertBsonArray(this, args![doc.get("id")?, "embedManySetArray"])?;
        assertBsonArray(this, args![doc.get("id")?, "embedManyAddToSet"])?;

        // Check that the value is changed properly
        col_push.unset(&[at(1)])?;
        col_set.unset(&[at(1)])?;
        col_set_array.unset(&[at(1)])?;
        col_add_to_set.unset(&[at(1)])?;
        doc = this.dm().call("merge", args![doc])?;
        doc.set("embedManyPush", &col_push)?;
        doc.set("embedManySet", &col_set)?;
        doc.set("embedManySetArray", &col_set_array)?;
        doc.set("embedManyAddToSet", &col_add_to_set)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assertBsonArray(this, args![doc.get("id")?, "embedManyPush"])?;
        assertBsonObject(this, args![doc.get("id")?, "embedManySet"])?;
        assertBsonArray(this, args![doc.get("id")?, "embedManySetArray"])?;
        assertBsonArray(this, args![doc.get("id")?, "embedManyAddToSet"])?;
        Ok(())
    });
}

#[test]
fn testReferenceMany() {
    run(&TEST, "testReferenceMany", |this| {
        let mut col_push = new(
            ARRAY_COLLECTION,
            args![array![
                new(GH453_REFERENCED_DOCUMENT, &[])?,
                new(GH453_REFERENCED_DOCUMENT, &[])?,
                new(GH453_REFERENCED_DOCUMENT, &[])?
            ]],
        )?;
        let mut col_set = col_push.call(
            "map",
            args![closure(|a| {
                let v = param(a, 0);
                clone_object(&v)
            })],
        )?;
        let mut col_set_array = col_push.call(
            "map",
            args![closure(|a| {
                let v = param(a, 0);
                clone_object(&v)
            })],
        )?;
        let mut col_add_to_set = col_push.call(
            "map",
            args![closure(|a| {
                let v = param(a, 0);
                clone_object(&v)
            })],
        )?;

        let dm = this.dm();

        col_push.call(
            "forAll",
            args![{
                let dm = dm.clone();
                closure(move |a| {
                    let k = param(a, 0);
                    let v = param(a, 1);
                    dm.call("persist", args![v])?;

                    Ok(Value::Bool(true))
                })
            }],
        )?;
        col_set.call(
            "forAll",
            args![{
                let dm = dm.clone();
                closure(move |a| {
                    let k = param(a, 0);
                    let v = param(a, 1);
                    dm.call("persist", args![v])?;

                    Ok(Value::Bool(true))
                })
            }],
        )?;
        col_set_array.call(
            "forAll",
            args![{
                let dm = dm.clone();
                closure(move |a| {
                    let k = param(a, 0);
                    let v = param(a, 1);
                    dm.call("persist", args![v])?;

                    Ok(Value::Bool(true))
                })
            }],
        )?;
        col_add_to_set.call(
            "forAll",
            args![{
                let dm = dm.clone();
                closure(move |a| {
                    let k = param(a, 0);
                    let v = param(a, 1);
                    dm.call("persist", args![v])?;

                    Ok(Value::Bool(true))
                })
            }],
        )?;

        let mut doc = new(GH453_DOCUMENT, &[])?;
        doc.set("referenceManyPush", &col_push)?;
        doc.set("referenceManySet", &col_set)?;
        doc.set("referenceManySetArray", &col_set_array)?;
        doc.set("referenceManyAddToSet", &col_add_to_set)?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        // No need to assert the value of the referenced document structure
        assertBsonArray(this, args![doc.get("id")?, "referenceManyPush"])?;
        assertBsonArray(this, args![doc.get("id")?, "referenceManySet"])?;
        assertBsonArray(this, args![doc.get("id")?, "referenceManySetArray"])?;
        assertBsonArray(this, args![doc.get("id")?, "referenceManyAddToSet"])?;

        // Check that the value is changed properly
        col_push.unset(&[at(1)])?;
        col_set.unset(&[at(1)])?;
        col_set_array.unset(&[at(1)])?;
        col_add_to_set.unset(&[at(1)])?;
        doc.set("referenceManyPush", &col_push)?;
        doc.set("referenceManySet", &col_set)?;
        doc.set("referenceManySetArray", &col_set_array)?;
        doc.set("referenceManyAddToSet", &col_add_to_set)?;

        // Merging must be done after re-assigning the collections, as the
        // referenced documents must be re-persisted through the merge cascade.
        doc = this.dm().call("merge", args![doc])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assertBsonArray(this, args![doc.get("id")?, "referenceManyPush"])?;
        assertBsonObject(this, args![doc.get("id")?, "referenceManySet"])?;
        assertBsonArray(this, args![doc.get("id")?, "referenceManySetArray"])?;
        assertBsonArray(this, args![doc.get("id")?, "referenceManyAddToSet"])?;
        Ok(())
    });
}

fn assertBsonArray(this: &Case, a: &[Value]) -> R {
    let document_id = param(a, 0);
    let field_name = param(a, 1);
    assertBsonType(this, args![4, document_id, field_name])?;
    Ok(Value::Null)
}

fn assertBsonObject(this: &Case, a: &[Value]) -> R {
    let document_id = param(a, 0);
    let field_name = param(a, 1);
    assertBsonType(this, args![3, document_id, field_name])?;
    Ok(Value::Null)
}

fn assertBsonType(this: &Case, a: &[Value]) -> R {
    let bson_type = param(a, 0);
    let document_id = param(a, 1);
    let field_name = param(a, 2);
    let mut criteria = array! { "_id" => document_id };

    if identical(&bson_type, 4) {
        // See: https://jira.mongodb.org/browse/SERVER-1475
        criteria.write(
            &[at("$where")],
            sprintf(args!["Array.isArray(this.%s)", field_name])?,
        )?;
    } else {
        criteria.write(&[at(&field_name)], array! { "$type" => bson_type })?;
    }

    assert_not_null(
        this.dm()
            .call("getRepository", args![GH453_DOCUMENT])?
            .call("findOneBy", args![criteria])?,
    );
    Ok(Value::Null)
}

fn assertBsonArrayAndValue(this: &Case, a: &[Value]) -> R {
    let expected_value = param(a, 0);
    let document_id = param(a, 1);
    let field_name = param(a, 2);
    assertBsonTypeAndValue(this, args![4, expected_value, document_id, field_name])?;
    Ok(Value::Null)
}

fn assertBsonObjectAndValue(this: &Case, a: &[Value]) -> R {
    let expected_value = param(a, 0);
    let document_id = param(a, 1);
    let field_name = param(a, 2);
    assertBsonTypeAndValue(this, args![3, expected_value, document_id, field_name])?;
    Ok(Value::Null)
}

fn assertBsonTypeAndValue(this: &Case, a: &[Value]) -> R {
    let bson_type = param(a, 0);
    let mut expected_value = param(a, 1);
    let document_id = param(a, 2);
    let field_name = param(a, 3);
    if identical(&bson_type, 4) {
        expected_value = array_values(args![cast_array(&expected_value)])?;
    } else if identical(&bson_type, 3) {
        expected_value = cast_object(&expected_value);
    }

    let mut criteria =
        array! { "_id" => document_id, "$and" => array![array! { field_name => expected_value }] };

    if identical(&bson_type, 4) {
        // See: https://jira.mongodb.org/browse/SERVER-1475
        criteria.write(
            &[at("$and"), Step::Push],
            array! { "$where" => sprintf(args!["Array.isArray(this.%s)", field_name])? },
        )?;
    } else {
        criteria.write(
            &[at("$and"), Step::Push],
            array! { field_name => array! { "$type" => bson_type } },
        )?;
    }

    assert_not_null(
        this.dm()
            .call("getRepository", args![GH453_DOCUMENT])?
            .call("findOneBy", args![criteria])?,
    );
    Ok(Value::Null)
}

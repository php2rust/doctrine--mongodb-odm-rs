//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/UpsertTest.php

use crate::php::*;

const UPSERT_TEST_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UpsertTestUser";
const UPSERT_TEST_USER_EMBEDDED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UpsertTestUserEmbedded";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

/// The classes of the file.
pub fn declare() {
    class(UPSERT_TEST_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("nullableField").attribute("Field", named! { nullable: true }))
        .property(property("nullableEmbedOne").attribute(
            "EmbedOne",
            named! { targetDocument: UPSERT_TEST_USER_EMBEDDED, nullable: true },
        ))
        .property(property("nullableReferenceOne").attribute(
            "ReferenceOne",
            named! { targetDocument: UPSERT_TEST_USER, cascade: "persist", nullable: true },
        ))
        .property(property("embedMany").attribute(
            "EmbedMany",
            named! { targetDocument: UPSERT_TEST_USER_EMBEDDED },
        ))
        .method("__construct", |this, _| {
            this.set("id", text(&new(OBJECT_ID, &[])?))?;
            Ok(Value::Null)
        })
        .declare();
    class(UPSERT_TEST_USER_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(property("test").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UpsertTest",
    ..TestClass::BASE
};

// Tests for "MongoCursorException: Cannot apply $push/$pushAll modifier to non-array" error.
//
// Embedded document with provided id should not be upserted.
#[test]
fn testUpsertEmbedManyDoesNotCreateObject() {
    run(&TEST, "testUpsertEmbedManyDoesNotCreateObject", |this| {
        let mut test = new(UPSERT_TEST_USER, &[])?;

        let embedded = new(UPSERT_TEST_USER_EMBEDDED, &[])?;
        embedded.set("test", "test")?;

        test.write(&[property_step("embedMany"), Step::Push], &embedded)?;

        this.dm().call("persist", args![test])?;

        assert_false(this.uow().call("isScheduledForInsert", args![test])?);
        assert_true(this.uow().call("isScheduledForUpsert", args![test])?);

        assert_true(this.uow().call("isScheduledForInsert", args![embedded])?);
        assert_false(this.uow().call("isScheduledForUpsert", args![embedded])?);

        this.dm().call("flush", &[])?;
        Ok(())
    });
}

#[test]
fn testUpsertDoesNotOverwriteNullableFieldsOnNull() {
    run(
        &TEST,
        "testUpsertDoesNotOverwriteNullableFieldsOnNull",
        |this| {
            let test = new(UPSERT_TEST_USER, &[])?;

            test.set("nullableField", "value")?;
            test.set("nullableReferenceOne", new(UPSERT_TEST_USER, &[])?)?;
            test.set("nullableEmbedOne", new(UPSERT_TEST_USER_EMBEDDED, &[])?)?;

            this.dm().call("persist", args![test])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let upsert = new(UPSERT_TEST_USER, &[])?;

            // Re-use old ID but don't set any other values
            upsert.set("id", test.get("id")?)?;

            this.dm().call("persist", args![upsert])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let upsert_result = this
                .dm()
                .call("find", args![UPSERT_TEST_USER, test.get("id")?])?;

            assert_not_null(upsert_result.get("nullableField")?);
            assert_not_null(upsert_result.get("nullableReferenceOne")?);
            assert_not_null(upsert_result.get("nullableEmbedOne")?);
            Ok(())
        },
    );
}

#[test]
fn testUpsertsWritesNullableFieldsOnInsert() {
    run(&TEST, "testUpsertsWritesNullableFieldsOnInsert", |this| {
        let test = new(UPSERT_TEST_USER, &[])?;
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;

        let collection = this
            .dm()
            .call("getDocumentCollection", args![UPSERT_TEST_USER])?;
        let result = collection.call(
            "findOne",
            args![array! { "_id" => new(OBJECT_ID, args![test.get("id")?])? }],
        )?;

        assert_equals(
            array! { "_id" => new(OBJECT_ID, args![test.get("id")?])?, "nullableField" => Value::Null, "nullableReferenceOne" => Value::Null, "nullableEmbedOne" => Value::Null },
            &result,
        );
        Ok(())
    });
}

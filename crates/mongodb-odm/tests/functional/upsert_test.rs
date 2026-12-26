//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/UpsertTest.php

use std::sync::Once;

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, EmbedMany, EmbedOne, EmbeddedDocument, Field, Id, ReferenceOne,
};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::ObjectId;

use crate::require_server;
use crate::support::{TestCase, declare, get, new_object, new_object_id, set};

const UPSERT_TEST_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UpsertTestUser";
const UPSERT_TEST_USER_EMBEDDED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\UpsertTestUserEmbedded";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut nullable_field = Field::default();
        nullable_field.field.nullable = true;
        let mut nullable_embed_one = EmbedOne::target(UPSERT_TEST_USER_EMBEDDED);
        nullable_embed_one.0.field.nullable = true;
        let mut nullable_reference_one = ReferenceOne::target(UPSERT_TEST_USER);
        nullable_reference_one.0.cascade = Value::from("persist");
        nullable_reference_one.0.field.nullable = true;
        declare(
            UPSERT_TEST_USER,
            None,
            &[
                "id",
                "nullableField",
                "nullableEmbedOne",
                "nullableReferenceOne",
                "embedMany",
            ],
            ClassAttributes::new(UPSERT_TEST_USER)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("nullableField", [nullable_field.into()])
                .property("nullableEmbedOne", [nullable_embed_one.into()])
                .property("nullableReferenceOne", [nullable_reference_one.into()])
                .property(
                    "embedMany",
                    [EmbedMany::target(UPSERT_TEST_USER_EMBEDDED).into()],
                ),
        );
        declare(
            UPSERT_TEST_USER_EMBEDDED,
            None,
            &["test"],
            ClassAttributes::new(UPSERT_TEST_USER_EMBEDDED)
                .class(EmbeddedDocument)
                .property("test", [Field::typed("string").into()]),
        );
    });
    TestCase::new(test, &[UPSERT_TEST_USER, UPSERT_TEST_USER_EMBEDDED])
}

/// `new UpsertTestUser()`: the constructor sets an id.
fn new_user() -> Object {
    let user = new_object(UPSERT_TEST_USER);
    set(&user, "id", new_object_id());
    user
}

#[test]
fn testUpsertEmbedManyDoesNotCreateObject() {
    require_server!();
    let t = setup("UpsertTest::testUpsertEmbedManyDoesNotCreateObject");
    let test = new_user();

    let embedded = new_object(UPSERT_TEST_USER_EMBEDDED);
    set(&embedded, "test", "test");

    set(
        &test,
        "embedMany",
        PhpArray::list([Value::Object(embedded.clone())]),
    );

    t.dm.persist(&test).unwrap();
    let uow = t.dm.get_unit_of_work();
    assert!(!uow.is_scheduled_for_insert(&test));
    assert!(uow.is_scheduled_for_upsert(&test));
    assert!(uow.is_scheduled_for_insert(&embedded));
    assert!(!uow.is_scheduled_for_upsert(&embedded));

    t.dm.flush().unwrap();
}

#[test]
fn testUpsertDoesNotOverwriteNullableFieldsOnNull() {
    require_server!();
    let t = setup("UpsertTest::testUpsertDoesNotOverwriteNullableFieldsOnNull");
    let test = new_user();
    set(&test, "nullableField", "value");
    set(&test, "nullableReferenceOne", Value::Object(new_user()));
    set(
        &test,
        "nullableEmbedOne",
        Value::Object(new_object(UPSERT_TEST_USER_EMBEDDED)),
    );

    t.dm.persist(&test).unwrap();
    t.dm.flush().unwrap();
    t.dm.clear().unwrap();

    let upsert = new_user();

    // Re-use old ID but don't set any other values
    set(&upsert, "id", get(&test, "id"));

    t.dm.persist(&upsert).unwrap();
    t.dm.flush().unwrap();
    t.dm.clear().unwrap();

    let upsert_result =
        t.dm.find(UPSERT_TEST_USER, &get(&test, "id"))
            .unwrap()
            .expect("an UpsertTestUser");
    assert!(!get(&upsert_result, "nullableField").is_null());
    assert!(!get(&upsert_result, "nullableReferenceOne").is_null());
    assert!(!get(&upsert_result, "nullableEmbedOne").is_null());
}

#[test]
fn testUpsertsWritesNullableFieldsOnInsert() {
    require_server!();
    let t = setup("UpsertTest::testUpsertsWritesNullableFieldsOnInsert");
    let test = new_user();
    t.dm.persist(&test).unwrap();
    t.dm.flush().unwrap();

    let id = get(&test, "id")
        .to_php_string()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let object_id = || ObjectId::parse(id.as_bytes()).unwrap().object();
    let collection = t.dm.get_document_collection(UPSERT_TEST_USER).unwrap();
    let result = collection
        .find_one(
            &Value::Array(php_array! { "_id" => object_id() }),
            &PhpArray::new(),
        )
        .unwrap();

    let expected = Value::Array(php_array! {
        "_id" => object_id(),
        "nullableField" => Value::Null,
        "nullableReferenceOne" => Value::Null,
        "nullableEmbedOne" => Value::Null,
    });
    assert!(
        loose_equals(&expected, &result),
        "{expected:?} != {result:?}"
    );
}

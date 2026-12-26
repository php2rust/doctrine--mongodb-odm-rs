//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/CustomFieldNameTest.php

use std::sync::Once;

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{ClassAttributes, Document, Field, Id};

use crate::require_server;
use crate::support::{TestCase, at, declare, get, new_object, set};

const CUSTOM_FIELD_NAME: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomFieldName";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut username = Field::typed("string");
        username.field.name = Some("login".to_owned());
        declare(
            CUSTOM_FIELD_NAME,
            None,
            &["id", "username"],
            ClassAttributes::new(CUSTOM_FIELD_NAME)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("username", [username.into()]),
        );
    });
    TestCase::new(test, &[CUSTOM_FIELD_NAME])
}

fn persist_test(t: &TestCase) -> php2rs_compatibility_tools::value::Object {
    let test = new_object(CUSTOM_FIELD_NAME);
    set(&test, "username", "test");
    t.dm.persist(&test).unwrap();
    t.dm.flush().unwrap();
    test
}

fn find_one(t: &TestCase) -> Value {
    t.dm.get_document_collection(CUSTOM_FIELD_NAME)
        .unwrap()
        .find_one(&Value::Array(PhpArray::new()), &PhpArray::new())
        .unwrap()
}

#[test]
fn testInsertSetsLoginInsteadOfUsername() {
    require_server!();
    let t = setup("CustomFieldNameTest::testInsertSetsLoginInsteadOfUsername");
    persist_test(&t);
    let test = find_one(&t);
    let Value::Array(array) = &test else {
        panic!("a document array");
    };
    assert!(array.contains_key(&"login".into()));
    assert_eq!(Value::from("test"), at(&test, "login"));
}

#[test]
fn testHydration() {
    require_server!();
    let t = setup("CustomFieldNameTest::testHydration");
    let test = persist_test(&t);
    t.dm.clear().unwrap();
    let test = t.dm.find(CUSTOM_FIELD_NAME, &get(&test, "id")).unwrap();
    let test = test.expect("the document");
    assert_eq!(Value::from("test"), get(&test, "username"));
}

#[test]
fn testUpdateSetsLoginInsteadOfUsername() {
    require_server!();
    let t = setup("CustomFieldNameTest::testUpdateSetsLoginInsteadOfUsername");
    let test = persist_test(&t);
    t.dm.clear().unwrap();
    let test =
        t.dm.find(CUSTOM_FIELD_NAME, &get(&test, "id"))
            .unwrap()
            .unwrap();
    set(&test, "username", "ok");
    t.dm.flush().unwrap();
    let test = find_one(&t);
    assert!(matches!(&test, Value::Array(a) if a.contains_key(&"login".into())));
    assert_eq!(Value::from("ok"), at(&test, "login"));
}

#[test]
fn testFindOneQueryIsPrepared() {
    require_server!();
    let t = setup("CustomFieldNameTest::testFindOneQueryIsPrepared");
    persist_test(&t);
    t.dm.clear().unwrap();
    let test =
        t.dm.get_repository(CUSTOM_FIELD_NAME)
            .unwrap()
            .find_one_by(&php_array! { "username" => "test" }, None)
            .unwrap()
            .expect("the document");
    assert_eq!(Value::from("test"), get(&test, "username"));
}

#[test]
fn testFindQueryIsPrepared() {
    require_server!();
    let t = setup("CustomFieldNameTest::testFindQueryIsPrepared");
    persist_test(&t);
    t.dm.clear().unwrap();
    let test =
        t.dm.get_repository(CUSTOM_FIELD_NAME)
            .unwrap()
            .find_one_by(&php_array! { "username" => "test" }, None)
            .unwrap()
            .expect("the document");
    assert_eq!(Value::from("test"), get(&test, "username"));
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/PrePersistTest.php

use std::sync::Once;

use php2rs_compatibility_tools::value::Value;
use php2rs_doctrine_mongodb_odm::event;
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, MappingAttribute,
};
use php2rs_doctrine_mongodb_odm::object::{register_method, void_method};

use crate::require_server;
use crate::support::{TestCase, declare, get, new_object, set};

const PRE_PERSIST_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\PrePersistTestDocument";

/// `$this->$property++`.
fn increment(this: &php2rs_compatibility_tools::value::Object, property: &str) {
    let next = match get(this, property) {
        Value::Int(n) => n + 1,
        _ => 1,
    };
    set(this, property, next);
}

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        declare(
            PRE_PERSIST_TEST_DOCUMENT,
            None,
            &["prePersist", "preUpdate", "id", "field"],
            ClassAttributes::new(PRE_PERSIST_TEST_DOCUMENT)
                .class(Document::default())
                .class(MappingAttribute::HasLifecycleCallbacks)
                .property("id", [Id::default().into()])
                .property("field", [Field::typed("string").into()])
                .method(
                    "prePersist",
                    [MappingAttribute::LifecycleCallback(event::PRE_PERSIST)],
                )
                .method(
                    "preUpdate",
                    [MappingAttribute::LifecycleCallback(event::PRE_UPDATE)],
                ),
        );
        register_method(
            PRE_PERSIST_TEST_DOCUMENT,
            "prePersist",
            void_method(|this, _| {
                increment(this, "prePersist");
                Ok(())
            }),
        );
        register_method(
            PRE_PERSIST_TEST_DOCUMENT,
            "preUpdate",
            void_method(|this, _| {
                increment(this, "preUpdate");
                Ok(())
            }),
        );
    });
    TestCase::new(test, &[PRE_PERSIST_TEST_DOCUMENT])
}

#[test]
fn testPrePersist() {
    require_server!();
    let t = setup("PrePersistTest::testPrePersist");
    let test = new_object(PRE_PERSIST_TEST_DOCUMENT);
    t.dm.persist(&test).unwrap();
    t.dm.persist(&test).unwrap();
    t.dm.flush().unwrap();
    t.dm.flush().unwrap();

    assert_eq!(Value::Int(1), get(&test, "prePersist"));

    set(&test, "field", "test");
    t.dm.flush().unwrap();
    t.dm.flush().unwrap();

    assert_eq!(Value::Int(1), get(&test, "preUpdate"));
}

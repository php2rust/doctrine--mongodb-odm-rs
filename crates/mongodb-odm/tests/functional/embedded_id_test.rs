//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/EmbeddedIdTest.php

use std::sync::Once;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, EmbedMany, EmbedOne, EmbeddedDocument, Id,
};

use crate::support::{TestCase, declare, get, new_object, new_object_id, set, thrown};

const EMBEDDED_ID_TEST_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedIdTestUser";
const EMBEDDED_STRATEGY_NONE_ID_TEST_USER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedStrategyNoneIdTestUser";
const DEFAULT_ID_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DefaultIdEmbeddedDocument";
const DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DefaultIdStrategyNoneEmbeddedDocument";

/// `setUp()`. Persisting reaches no server: these tests run without one.
fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for (class, target) in [
            (EMBEDDED_ID_TEST_USER, DEFAULT_ID_EMBEDDED_DOCUMENT),
            (
                EMBEDDED_STRATEGY_NONE_ID_TEST_USER,
                DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT,
            ),
        ] {
            declare(
                class,
                None,
                &["id", "embedOne", "embedMany"],
                ClassAttributes::new(class)
                    .class(Document::default())
                    .property("id", [Id::default().into()])
                    .property("embedOne", [EmbedOne::target(target).into()])
                    .property("embedMany", [EmbedMany::target(target).into()]),
            );
        }
        declare(
            DEFAULT_ID_EMBEDDED_DOCUMENT,
            None,
            &["id"],
            ClassAttributes::new(DEFAULT_ID_EMBEDDED_DOCUMENT)
                .class(EmbeddedDocument)
                .property("id", [Id::default().into()]),
        );
        declare(
            DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT,
            None,
            &["id"],
            ClassAttributes::new(DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT)
                .class(EmbeddedDocument)
                .property("id", [Id::strategy("none").into()]),
        );
    });
    TestCase::new(
        test,
        &[
            EMBEDDED_ID_TEST_USER,
            EMBEDDED_STRATEGY_NONE_ID_TEST_USER,
            DEFAULT_ID_EMBEDDED_DOCUMENT,
            DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT,
        ],
    )
}

/// `new $class()`, with `$embedMany = []`.
fn new_user(class: &str) -> php2rs_compatibility_tools::value::Object {
    let user = new_object(class);
    set(&user, "embedMany", PhpArray::new());
    user
}

#[test]
fn testEmbeddedIdsAreGenerated() {
    let t = setup("EmbeddedIdTest::testEmbeddedIdsAreGenerated");
    let test = new_object(DEFAULT_ID_EMBEDDED_DOCUMENT);

    t.dm.persist(&test).unwrap();
    assert!(!get(&test, "id").is_null());
}

#[test]
fn testEmbeddedIdsAreNotOverwritten() {
    let t = setup("EmbeddedIdTest::testEmbeddedIdsAreNotOverwritten");
    let id = new_object_id();
    let test = new_object(DEFAULT_ID_EMBEDDED_DOCUMENT);
    set(&test, "id", id.as_str());

    t.dm.persist(&test).unwrap();

    assert_eq!(Value::from(id.as_str()), get(&test, "id"));
}

const MISSING_IDENTIFIER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DefaultIdStrategyNoneEmbeddedDocument uses NONE identifier generation strategy but no identifier was provided when persisting.";

#[test]
fn testEmbedOneDocumentWithMissingIdentifier() {
    let t = setup("EmbeddedIdTest::testEmbedOneDocumentWithMissingIdentifier");
    let user = new_user(EMBEDDED_STRATEGY_NONE_ID_TEST_USER);
    set(
        &user,
        "embedOne",
        Value::Object(new_object(DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT)),
    );

    let (class, message) = thrown(t.dm.persist(&user));
    assert_eq!("InvalidArgumentException", class);
    assert_eq!(MISSING_IDENTIFIER, message);
}

#[test]
fn testEmbedManyDocumentWithMissingIdentifier() {
    let t = setup("EmbeddedIdTest::testEmbedManyDocumentWithMissingIdentifier");
    let user = new_user(EMBEDDED_STRATEGY_NONE_ID_TEST_USER);
    set(
        &user,
        "embedMany",
        PhpArray::list([Value::Object(new_object(
            DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT,
        ))]),
    );

    let (class, message) = thrown(t.dm.persist(&user));
    assert_eq!("InvalidArgumentException", class);
    assert_eq!(MISSING_IDENTIFIER, message);
}

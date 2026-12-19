//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/DatabasesTest.php

use std::sync::{Arc, Once};

use php2rust_doctrine_mongodb_odm::DocumentManager;
use php2rust_doctrine_mongodb_odm::mapping::attributes::{ClassAttributes, Document, Id};

use crate::support::{create_test_document_manager, declare};

const TEST_CUSTOM_DATABASE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TestCustomDatabase";
const TEST_DEFAULT_DATABASE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TestDefaultDatabase";

/// `setUp()` with `getConfiguration()` setting the default database to
/// `test_default`. No query reaches the server.
fn dm() -> Arc<DocumentManager> {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        declare(
            TEST_CUSTOM_DATABASE,
            None,
            &["id"],
            ClassAttributes::new(TEST_CUSTOM_DATABASE)
                .class(Document {
                    db: Some("test_custom".to_owned()),
                    ..Document::default()
                })
                .property("id", [Id::default().into()]),
        );
        declare(
            TEST_DEFAULT_DATABASE,
            None,
            &["id"],
            ClassAttributes::new(TEST_DEFAULT_DATABASE)
                .class(Document::default())
                .property("id", [Id::default().into()]),
        );
    });
    create_test_document_manager(
        "test_default",
        &[TEST_CUSTOM_DATABASE, TEST_DEFAULT_DATABASE],
    )
}

#[test]
fn testCustomDatabase() {
    let dm = dm();
    assert_eq!(
        "test_custom",
        dm.get_document_database(TEST_CUSTOM_DATABASE)
            .unwrap()
            .database_name()
    );
}

#[test]
fn testDefaultDatabase() {
    let dm = dm();
    assert_eq!(
        "test_default",
        dm.get_document_database(TEST_DEFAULT_DATABASE)
            .unwrap()
            .database_name()
    );
}

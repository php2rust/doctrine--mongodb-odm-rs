//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReadOnlyPropertiesTest.php
//!
//! Upstream skips this test with the legacy proxy manager; the port has
//! only native lazy objects, so it always runs.

use std::sync::Once;

use php2rs_compatibility_tools::value::{Object, Value};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, ReferenceOne, register_attributes,
};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};

use crate::require_server;
use crate::support::{TestCase, declare_class_info, get, new_object, set};

const READ_ONLY_PROPERTIES: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadOnlyProperties";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        declare_class_info(
            ClassInfo::class(READ_ONLY_PROPERTIES)
                .property(
                    PropertyInfo::typed("id", "string", false)
                        .readonly()
                        .no_default(),
                )
                .property(
                    PropertyInfo::typed("name", "string", false)
                        .readonly()
                        .no_default(),
                )
                .property(PropertyInfo::typed("onlyRead", READ_ONLY_PROPERTIES, true).no_default()),
        );
        register_attributes(
            ClassAttributes::new(READ_ONLY_PROPERTIES)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("name", [Field::default().into()])
                .property(
                    "onlyRead",
                    [ReferenceOne::target(READ_ONLY_PROPERTIES).into()],
                ),
        );
    });
    TestCase::new(test, &[READ_ONLY_PROPERTIES])
}

/// `new ReadOnlyProperties($name)`.
fn new_document(name: &str) -> Object {
    let document = new_object(READ_ONLY_PROPERTIES);
    set(&document, "name", name);
    document
}

#[test]
fn testReadOnlyDocument() {
    require_server!();
    let t = setup("ReadOnlyPropertiesTest::testReadOnlyDocument");
    let document = new_document("Test Name");
    let only_read = new_document("Nested Name");
    set(&document, "onlyRead", Value::Object(only_read.clone()));
    t.dm.persist(&document).unwrap();
    t.dm.persist(&only_read).unwrap();
    t.dm.flush().unwrap();
    t.dm.clear().unwrap();

    let document =
        t.dm.get_repository(READ_ONLY_PROPERTIES)
            .unwrap()
            .find(&get(&document, "id"))
            .unwrap()
            .expect("the document");
    assert_eq!(Value::from("Test Name"), get(&document, "name"));
    let Value::Object(only_read) = get(&document, "onlyRead") else {
        panic!("a reference");
    };
    assert_eq!(Value::from("Nested Name"), get(&only_read, "name"));
}

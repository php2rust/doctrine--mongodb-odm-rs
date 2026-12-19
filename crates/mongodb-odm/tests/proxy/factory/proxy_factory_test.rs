//! Upstream: doctrine/mongodb-odm tests/Tests/Proxy/Factory/ProxyFactoryTest.php
//!
//! `testProxyInitializeWithException` mocks the client, and
//! `testCreateProxyForDocumentWithStaticProperties` reads a static property,
//! which the port's declared classes do not store: both are pending.

use std::sync::Once;

use php_value::Value;
use php2rust_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, register_attributes,
};
use php2rust_doctrine_mongodb_odm::object::DocumentObject;
use php2rust_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};

use crate::documents::{DOCUMENT_WITH_UNMAPPED_PROPERTIES, test_case};
use crate::support::{TestCase, declare_class_info, get, is_lazy_object, is_uninitialized};

const DOCUMENT_WITH_STATIC_PROPERTY: &str = "Documents\\DocumentWithStaticProperty";

#[test]
fn testCreateProxyForDocumentWithUnmappedProperties() {
    let t = test_case(
        "ProxyFactoryTest::testCreateProxyForDocumentWithUnmappedProperties",
        &[DOCUMENT_WITH_UNMAPPED_PROPERTIES],
    );
    let proxy =
        t.dm.get_reference(DOCUMENT_WITH_UNMAPPED_PROPERTIES, &Value::from("123"))
            .unwrap();
    assert!(is_lazy_object(&proxy));

    // Disable initializer so we can access properties without initialising the object
    DocumentObject::of(&*proxy)
        .expect("a document")
        .mark_lazy_object_as_initialized();

    assert_eq!(Value::from("bar"), get(&proxy, "foo"));
}

/// What the static property rows check besides its value.
#[test]
fn a_static_property_does_not_load_the_document() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let text = |name: &str| PropertyInfo::typed(name, "string", false);
        declare_class_info(
            ClassInfo::class(DOCUMENT_WITH_STATIC_PROPERTY)
                .property(text("id").no_default())
                .property(text("foo").static_property().default_value("bar".into()))
                .property(text("mappedField").no_default()),
        );
        register_attributes(
            ClassAttributes::new(DOCUMENT_WITH_STATIC_PROPERTY)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("mappedField", [Field::default().into()]),
        );
    });
    let t = TestCase::new("ProxyFactoryTest::static", &[DOCUMENT_WITH_STATIC_PROPERTY]);
    let proxy =
        t.dm.get_reference(DOCUMENT_WITH_STATIC_PROPERTY, &Value::from("123"))
            .unwrap();
    assert!(is_lazy_object(&proxy));
    assert!(!proxy.properties().contains_key(&"foo".into()));
    assert!(is_uninitialized(&t, &proxy));
}

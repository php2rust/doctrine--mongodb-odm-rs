//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/TypedPropertiesTest.php

use std::sync::Once;

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, EmbedMany, EmbedOne, EmbeddedDocument, Field, Id, ReferenceOne,
    register_attributes,
};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};

use crate::array_collection::array_collection;
use crate::require_server;
use crate::support::{
    TestCase, append, assert_same, count, declare_class_info, flush_and_clear, get, index,
    new_object, object, set,
};

const TYPED_DOCUMENT: &str = "Documents\\TypedDocument";
const TYPED_EMBEDDED_DOCUMENT: &str = "Documents\\TypedEmbeddedDocument";
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";

fn declare() {
    let required = |name: &str, ty: &str| PropertyInfo::typed(name, ty, false).no_default();
    let nullable = |name: &str, ty: &str| PropertyInfo::typed(name, ty, true).no_default();
    let initialized =
        |name: &str, ty: &str| PropertyInfo::typed(name, ty, true).default_value(Value::Null);
    declare_class_info(
        ClassInfo::class(TYPED_DOCUMENT)
            .property(required("id", "string"))
            .property(required("name", "string"))
            .property(required("embedOne", TYPED_EMBEDDED_DOCUMENT))
            .property(nullable("nullableEmbedOne", TYPED_EMBEDDED_DOCUMENT))
            .property(initialized(
                "initializedNullableEmbedOne",
                TYPED_EMBEDDED_DOCUMENT,
            ))
            .property(required("referenceOne", TYPED_DOCUMENT))
            .property(nullable("nullableReferenceOne", TYPED_DOCUMENT))
            .property(initialized(
                "initializedNullableReferenceOne",
                TYPED_DOCUMENT,
            ))
            .property(required("embedMany", COLLECTION)),
    );
    let embed = |nullable: bool| {
        let mut embed = EmbedOne::target(TYPED_EMBEDDED_DOCUMENT);
        embed.0.field.nullable = nullable;
        embed.into()
    };
    let reference = |nullable: bool| {
        let mut reference = ReferenceOne::target(TYPED_DOCUMENT);
        reference.0.field.nullable = nullable;
        reference.into()
    };
    register_attributes(
        ClassAttributes::new(TYPED_DOCUMENT)
            .class(Document::default())
            .property("id", [Id::default().into()])
            .property("name", [Field::typed("string").into()])
            .property("embedOne", [embed(false)])
            .property("nullableEmbedOne", [embed(true)])
            .property("initializedNullableEmbedOne", [embed(true)])
            .property("referenceOne", [reference(false)])
            .property("nullableReferenceOne", [reference(true)])
            .property("initializedNullableReferenceOne", [reference(true)])
            .property(
                "embedMany",
                [EmbedMany::target(TYPED_EMBEDDED_DOCUMENT).into()],
            ),
    );
    declare_class_info(
        ClassInfo::class(TYPED_EMBEDDED_DOCUMENT)
            .property(required("name", "string"))
            .property(required("number", "int")),
    );
    register_attributes(
        ClassAttributes::new(TYPED_EMBEDDED_DOCUMENT)
            .class(EmbeddedDocument)
            .property("name", [Field::typed("string").into()])
            .property("number", [Field::typed("int").into()]),
    );
}

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(declare);
    TestCase::new(test, &[TYPED_DOCUMENT, TYPED_EMBEDDED_DOCUMENT])
}

/// `new TypedDocument()` with a name.
fn new_document(name: &str) -> Object {
    let document = new_object(TYPED_DOCUMENT);
    set(&document, "embedMany", array_collection([]));
    set(&document, "name", name);
    document
}

/// `new TypedEmbeddedDocument($name, $number)`.
fn new_embedded(name: &str, number: i64) -> Value {
    let embedded = new_object(TYPED_EMBEDDED_DOCUMENT);
    set(&embedded, "name", name);
    set(&embedded, "number", number);
    Value::Object(embedded)
}

/// `$document->getEmbedMany()->getValues()`.
fn embedded_values(document: &Object) -> Value {
    let embedded = get(document, "embedMany");
    let count = i64::try_from(count(&embedded)).unwrap();
    Value::Array(PhpArray::list((0..count).map(|i| index(&embedded, i))))
}

#[track_caller]
fn assert_equals(expected: &Value, actual: &Value) {
    assert!(loose_equals(expected, actual), "{expected:?} {actual:?}");
}

#[test]
fn testPersistNew() {
    require_server!();
    let t = setup("TypedPropertiesTest::testPersistNew");
    let reference = new_document("alcaeus");
    t.dm.persist(&reference).unwrap();

    let doc = new_document("Maciej");
    set(&doc, "embedOne", new_embedded("The answer", 42));
    set(&doc, "referenceOne", Value::Object(reference.clone()));
    append(&doc, "embedMany", new_embedded("Lucky number", 7));
    t.dm.persist(&doc).unwrap();
    flush_and_clear(&t);

    let find = |document: &Object| {
        t.dm.find(TYPED_DOCUMENT, &get(document, "id"))
            .unwrap()
            .expect("the document")
    };
    let reference = find(&reference);
    let saved = find(&doc);
    assert_eq!(get(&doc, "id"), get(&saved, "id"));
    assert_eq!(get(&doc, "name"), get(&saved, "name"));
    assert_equals(&get(&doc, "embedOne"), &get(&saved, "embedOne"));
    assert_same(&reference, object(&get(&saved, "referenceOne")));
    assert_equals(&embedded_values(&doc), &embedded_values(&saved));
}

#[test]
fn testProxying() {
    require_server!();
    let t = setup("TypedPropertiesTest::testProxying");
    let doc = new_document("Maciej");
    set(&doc, "embedOne", new_embedded("The answer", 42));
    append(&doc, "embedMany", new_embedded("Lucky number", 7));
    t.dm.persist(&doc).unwrap();
    flush_and_clear(&t);

    let proxy =
        t.dm.get_reference(TYPED_DOCUMENT, &get(&doc, "id"))
            .unwrap();
    assert_eq!(get(&doc, "id"), get(&proxy, "id"));
    assert_eq!(get(&doc, "name"), get(&proxy, "name"));
    assert_equals(&get(&doc, "embedOne"), &get(&proxy, "embedOne"));
    assert_equals(&embedded_values(&doc), &embedded_values(&proxy));
}

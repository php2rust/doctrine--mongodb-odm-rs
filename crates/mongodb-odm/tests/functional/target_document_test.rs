//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/TargetDocumentTest.php

use std::sync::Once;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Id, MappedSuperclass, ReferenceOne, register_attributes,
};
use php2rs_doctrine_mongodb_odm::mapping::mapping_exception;
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};

use crate::require_server;
use crate::support::{TestCase, declare, declare_class_info, get, new_object, set};

const TARGET_DOCUMENT_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TargetDocumentTestDocument";
const ABSTRACT_TARGET_DOCUMENT_TEST_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AbstractTargetDocumentTestReference";
const TARGET_DOCUMENT_TEST_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TargetDocumentTestReference";
const INVALID_TARGET_DOCUMENT_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\InvalidTargetDocumentTestDocument";
const INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\InvalidDiscriminatorTargetsTestDocument";
const SOME_INVALID_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SomeInvalidClass";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        declare(
            TARGET_DOCUMENT_TEST_DOCUMENT,
            None,
            &["id", "reference"],
            ClassAttributes::new(TARGET_DOCUMENT_TEST_DOCUMENT)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property(
                    "reference",
                    [ReferenceOne::target(TARGET_DOCUMENT_TEST_REFERENCE).into()],
                ),
        );
        declare_class_info(
            ClassInfo::class(ABSTRACT_TARGET_DOCUMENT_TEST_REFERENCE)
                .abstract_class()
                .property(PropertyInfo::new("id")),
        );
        register_attributes(
            ClassAttributes::new(ABSTRACT_TARGET_DOCUMENT_TEST_REFERENCE)
                .class(MappedSuperclass::default())
                .property("id", [Id::default().into()]),
        );
        declare(
            TARGET_DOCUMENT_TEST_REFERENCE,
            Some(ABSTRACT_TARGET_DOCUMENT_TEST_REFERENCE),
            &[],
            ClassAttributes::new(TARGET_DOCUMENT_TEST_REFERENCE).class(Document::default()),
        );
        declare(
            INVALID_TARGET_DOCUMENT_TEST_DOCUMENT,
            None,
            &["id", "reference"],
            ClassAttributes::new(INVALID_TARGET_DOCUMENT_TEST_DOCUMENT)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property(
                    "reference",
                    [ReferenceOne::target(SOME_INVALID_CLASS).into()],
                ),
        );
        let mut reference = ReferenceOne::default();
        reference.0.discriminator_field = Some("referencedClass".to_owned());
        reference.0.discriminator_map = Some(php_array! { "Foo" => SOME_INVALID_CLASS });
        declare(
            INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT,
            None,
            &["id", "reference"],
            ClassAttributes::new(INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("reference", [reference.into()]),
        );
    });
    TestCase::new(
        test,
        &[
            TARGET_DOCUMENT_TEST_DOCUMENT,
            ABSTRACT_TARGET_DOCUMENT_TEST_REFERENCE,
            TARGET_DOCUMENT_TEST_REFERENCE,
            INVALID_TARGET_DOCUMENT_TEST_DOCUMENT,
            INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT,
        ],
    )
}

#[test]
fn testMappedSuperClassAsTargetDocument() {
    require_server!();
    let t = setup("TargetDocumentTest::testMappedSuperClassAsTargetDocument");
    let test = new_object(TARGET_DOCUMENT_TEST_DOCUMENT);
    set(
        &test,
        "reference",
        Value::Object(new_object(TARGET_DOCUMENT_TEST_REFERENCE)),
    );
    t.dm.persist(&test).unwrap();
    let Value::Object(reference) = get(&test, "reference") else {
        panic!("a reference");
    };
    t.dm.persist(&reference).unwrap();
    t.dm.flush().unwrap();
}

#[test]
fn testTargetDocumentIsResolvable() {
    let t = setup("TargetDocumentTest::testTargetDocumentIsResolvable");
    let expected = mapping_exception::invalid_target_document(
        SOME_INVALID_CLASS,
        INVALID_TARGET_DOCUMENT_TEST_DOCUMENT,
        "reference",
    );

    let test = new_object(INVALID_TARGET_DOCUMENT_TEST_DOCUMENT);
    set(&test, "reference", StdClass::object(PhpArray::new()));
    let error = t.dm.persist(&test).unwrap_err();
    assert_eq!(expected, error);
}

#[test]
fn testDiscriminatorTargetIsResolvable() {
    let t = setup("TargetDocumentTest::testDiscriminatorTargetIsResolvable");
    let expected = mapping_exception::invalid_class_in_reference_discriminator_map(
        SOME_INVALID_CLASS,
        INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT,
        "reference",
    );

    let test = new_object(INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT);
    set(&test, "reference", StdClass::object(PhpArray::new()));
    let error = t.dm.persist(&test).unwrap_err();
    assert_eq!(expected, error);
}

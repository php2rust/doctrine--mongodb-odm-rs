//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/TargetDocumentTest.php

use crate::php::*;

const TARGET_DOCUMENT_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TargetDocumentTestDocument";
const TARGET_DOCUMENT_TEST_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TargetDocumentTestReference";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const INVALID_TARGET_DOCUMENT_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\InvalidTargetDocumentTestDocument";
const STD_CLASS: &str = "stdClass";
const INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\InvalidDiscriminatorTargetsTestDocument";
const ABSTRACT_TARGET_DOCUMENT_TEST_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\AbstractTargetDocumentTestReference";

/// The classes of the file.
pub fn declare() {
    class(TARGET_DOCUMENT_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("reference").attribute(
            "ReferenceOne",
            named! { targetDocument: TARGET_DOCUMENT_TEST_REFERENCE },
        ))
        .declare();
    class(ABSTRACT_TARGET_DOCUMENT_TEST_REFERENCE)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(TARGET_DOCUMENT_TEST_REFERENCE)
        .extends(ABSTRACT_TARGET_DOCUMENT_TEST_REFERENCE)
        .attribute("Document", named! {})
        .declare();
    class(INVALID_TARGET_DOCUMENT_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("reference")
            .attribute("ReferenceOne", named! { targetDocument: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SomeInvalidClass" }))
        .declare();
    class(INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("reference")
            .attribute("ReferenceOne", named! { discriminatorField: "referencedClass", discriminatorMap: array! { "Foo" => "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SomeInvalidClass" } }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TargetDocumentTest",
    ..TestClass::BASE
};

#[test]
fn testMappedSuperClassAsTargetDocument() {
    run(&TEST, "testMappedSuperClassAsTargetDocument", |this| {
        let test = new(TARGET_DOCUMENT_TEST_DOCUMENT, &[])?;
        test.set("reference", new(TARGET_DOCUMENT_TEST_REFERENCE, &[])?)?;
        this.dm().call("persist", args![test])?;
        this.dm().call("persist", args![test.get("reference")?])?;
        this.dm().call("flush", &[])?;
        Ok(())
    });
}

#[test]
fn testTargetDocumentIsResolvable() {
    run(&TEST, "testTargetDocumentIsResolvable", |this| {
        expect_exception_object(call_static(
            MAPPING_EXCEPTION,
            "invalidTargetDocument",
            args![
                "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SomeInvalidClass",
                INVALID_TARGET_DOCUMENT_TEST_DOCUMENT,
                "reference"
            ],
        )?)
        .thrown_by(|| {
            let test = new(INVALID_TARGET_DOCUMENT_TEST_DOCUMENT, &[])?;
            test.set("reference", new(STD_CLASS, &[])?)?;
            this.dm().call("persist", args![test])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testDiscriminatorTargetIsResolvable() {
    run(&TEST, "testDiscriminatorTargetIsResolvable", |this| {
        expect_exception_object(call_static(
            MAPPING_EXCEPTION,
            "invalidClassInReferenceDiscriminatorMap",
            args![
                "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SomeInvalidClass",
                INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT,
                "reference"
            ],
        )?)
        .thrown_by(|| {
            let test = new(INVALID_DISCRIMINATOR_TARGETS_TEST_DOCUMENT, &[])?;
            test.set("reference", new(STD_CLASS, &[])?)?;
            this.dm().call("persist", args![test])?;
            Ok(())
        })?;
        Ok(())
    });
}

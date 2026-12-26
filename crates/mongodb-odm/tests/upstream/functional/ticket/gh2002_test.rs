//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2002Test.php

use crate::php::{test_case as base, *};

const GH2002_DOCUMENT_A: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2002DocumentA";
const GH2002_DOCUMENT_B: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2002DocumentB";
const GH2002_REFERENCE_WITHOUT_TARGET_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2002ReferenceWithoutTargetDocument";
const GH2002_REFERENCE_WITHOUT_TARGET_DOCUMENT_WITH_DISCRIMINATOR_FIELD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2002ReferenceWithoutTargetDocumentWithDiscriminatorField";
const GH2002_REFERENCE_WITH_DISCRIMINATOR_FIELD: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2002ReferenceWithDiscriminatorField";
const GH2002_REFERENCE_WITH_PARTIAL_DISCRIMINATOR_MAP: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2002ReferenceWithPartialDiscriminatorMap";
const GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_A: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2002DocumentWithDiscriminatorMapA";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_B: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2002DocumentWithDiscriminatorMapB";

/// The classes of the file.
pub fn declare() {
    class(GH2002_DOCUMENT_A)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "class" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("parentDocument").attribute(
            "ReferenceOne",
            named! { targetDocument: GH2002_DOCUMENT_A, cascade: "all" },
        ))
        .method("__construct", |this, a| {
            let parent_document = param(a, 0);
            this.set("parentDocument", &parent_document)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH2002_DOCUMENT_B)
        .extends(GH2002_DOCUMENT_A)
        .attribute("Document", named! {})
        .declare();
    class(GH2002_REFERENCE_WITHOUT_TARGET_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("parentDocument").attribute("ReferenceOne", named! { cascade: "all" }))
        .method("__construct", |this, a| {
            let parent_document = param(a, 0);
            this.set("parentDocument", &parent_document)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH2002_REFERENCE_WITHOUT_TARGET_DOCUMENT_WITH_DISCRIMINATOR_FIELD)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("parentDocument").attribute(
            "ReferenceOne",
            named! { discriminatorField: "referencedClass", cascade: "all" },
        ))
        .method("__construct", |this, a| {
            let parent_document = param(a, 0);
            this.set("parentDocument", &parent_document)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH2002_REFERENCE_WITH_DISCRIMINATOR_FIELD)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("parentDocument")
            .attribute("ReferenceOne", named! { targetDocument: GH2002_DOCUMENT_A, discriminatorField: "referencedClass", cascade: "all" }))
        .method("__construct", |this, a| {
        let parent_document = param(a, 0);
        this.set("parentDocument", &parent_document)?;
        Ok(Value::Null)
    })
        .declare();
    class(GH2002_REFERENCE_WITH_PARTIAL_DISCRIMINATOR_MAP)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("parentDocument")
            .attribute("ReferenceOne", named! { discriminatorField: "referencedClass", discriminatorMap: array! { "B" => GH2002_DOCUMENT_B }, cascade: "all" }))
        .method("__construct", |this, a| {
        let parent_document = param(a, 0);
        this.set("parentDocument", &parent_document)?;
        Ok(Value::Null)
    })
        .declare();
    class(GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_A)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "A" => GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_A } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("parentDocument").attribute(
            "ReferenceOne",
            named! { targetDocument: GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_A, cascade: "all" },
        ))
        .method("__construct", |this, a| {
            let parent_document = param(a, 0);
            this.set("parentDocument", &parent_document)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_B)
        .extends(GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_A)
        .attribute("Document", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2002Test",
    ..TestClass::BASE
};

#[test]
fn testBuildingReferenceCreatesCorrectStructure() {
    run_with(
        &TEST,
        "testBuildingReferenceCreatesCorrectStructure",
        &[getValidReferenceData],
        |this, a| {
            let expected_reference = param(a, 0);
            let document = param(a, 1);
            this.dm().call("persist", args![document])?;

            let metadata = this
                .dm()
                .call("getClassMetadata", args![get_class(args![document])?])?;
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("computeChangeSet", args![metadata, document])?;

            let data = this
                .dm()
                .call("getUnitOfWork", &[])?
                .call("getPersistenceBuilder", &[])?
                .call("prepareInsertData", args![document])?;

            base::assertArraySubset(this, args![expected_reference, data.at("parentDocument")?])?;
            Ok(())
        },
    );
}

fn getValidReferenceData(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "discriminatedDocument" => array! { "expectedReference" => array! { "$ref" => "GH2002DocumentA", "class" => GH2002_DOCUMENT_A }, "document" => new(GH2002_DOCUMENT_B, args![new(GH2002_DOCUMENT_A, &[])?])? }, "referenceWithoutTargetDocument" => array! { "expectedReference" => array! { "$ref" => "GH2002DocumentA", "_doctrine_class_name" => GH2002_DOCUMENT_A }, "document" => new(GH2002_REFERENCE_WITHOUT_TARGET_DOCUMENT, args![new(GH2002_DOCUMENT_A, &[])?])? }, "referenceWithoutTargetDocumentWithDiscriminatorField" => array! { "expectedReference" => array! { "$ref" => "GH2002DocumentA", "referencedClass" => GH2002_DOCUMENT_A }, "document" => new(GH2002_REFERENCE_WITHOUT_TARGET_DOCUMENT_WITH_DISCRIMINATOR_FIELD, args![new(GH2002_DOCUMENT_A, &[])?])? }, "referenceWithDiscriminatorField" => array! { "expectedReference" => array! { "$ref" => "GH2002DocumentA", "referencedClass" => GH2002_DOCUMENT_A }, "document" => new(GH2002_REFERENCE_WITH_DISCRIMINATOR_FIELD, args![new(GH2002_DOCUMENT_A, &[])?])? }, "referenceWithPartialDiscriminatorMapListedDocument" => array! { "expectedReference" => array! { "$ref" => "GH2002DocumentA", "referencedClass" => "B" }, "document" => new(GH2002_REFERENCE_WITH_PARTIAL_DISCRIMINATOR_MAP, args![new(GH2002_DOCUMENT_B, &[])?])? }, "documentWithDiscriminatorMapListedDocument" => array! { "expectedReference" => array! { "$ref" => "GH2002DocumentWithDiscriminatorMapA", "type" => "A" }, "document" => new(GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_A, args![new(GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_A, &[])?])? } },
    )
}

#[test]
fn testBuildingReferenceForUnlistedClassCausesException() {
    run_with(
        &TEST,
        "testBuildingReferenceForUnlistedClassCausesException",
        &[getInvalidReferenceData],
        |this, a| {
            let expected_exception_message = param(a, 0);
            let document = param(a, 1);
            this.dm().call("persist", args![document])?;

            let metadata = this
                .dm()
                .call("getClassMetadata", args![get_class(args![document])?])?;
            this.dm()
                .call("getUnitOfWork", &[])?
                .call("computeChangeSet", args![metadata, document])?;
            expect_exception(MAPPING_EXCEPTION)
                .message(&expected_exception_message)
                .thrown_by(|| {
                    this.dm()
                        .call("getUnitOfWork", &[])?
                        .call("getPersistenceBuilder", &[])?
                        .call("prepareInsertData", args![document])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

fn getInvalidReferenceData(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "referenceWithPartialDiscriminatorMapUnlistedDocument" => array! { "expectedExceptionMessage" => sprintf(args![r#"Document class "%s" is unlisted in the discriminator map."#, GH2002_DOCUMENT_A])?, "document" => new(GH2002_REFERENCE_WITH_PARTIAL_DISCRIMINATOR_MAP, args![new(GH2002_DOCUMENT_A, &[])?])? }, "documentWithDiscriminatorMapUnlistedDocument" => array! { "expectedExceptionMessage" => sprintf(args![r#"Document class "%s" is unlisted in the discriminator map."#, GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_B])?, "document" => new(GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_A, args![new(GH2002_DOCUMENT_WITH_DISCRIMINATOR_MAP_B, &[])?])? } },
    )
}

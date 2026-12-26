//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/AbstractAnnotationDriverTestCase.php

use crate::php::*;

const ANNOTATION_DRIVER_TEST_SUPER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AnnotationDriverTestSuper";
const ANNOTATION_DRIVER_TEST_PARENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AnnotationDriverTestParent";
const ANNOTATION_DRIVER_TEST_CHILD: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AnnotationDriverTestChild";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const COLUMN_WITHOUT_TYPE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ColumnWithoutType";
const STD_CLASS: &str = "stdClass";
const CMS_USER: &str = "Documents\\CmsUser";
const ANNOTATION_DRIVER_EMBEDDED_WITH_SHARD_KEY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AnnotationDriverEmbeddedWithShardKey";
const ANNOTATION_DRIVER_TEST_WRITE_CONCERN_MAJORITY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AnnotationDriverTestWriteConcernMajority";
const ANNOTATION_DRIVER_TEST_WRITE_CONCERN_UNACKNOWLEDGED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AnnotationDriverTestWriteConcernUnacknowledged";
const ANONYMOUS150: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractAnnotationDriverTestCase\\Anonymous150";
const ANONYMOUS162: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractAnnotationDriverTestCase\\Anonymous162";
const ANONYMOUS174: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractAnnotationDriverTestCase\\Anonymous174";
const ANONYMOUS186: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractAnnotationDriverTestCase\\Anonymous186";
const ANONYMOUS198: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractAnnotationDriverTestCase\\Anonymous198";
const ANONYMOUS210: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractAnnotationDriverTestCase\\Anonymous210";
const WRONG_VALUE_FOR_VALIDATION_VALIDATOR: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\WrongValueForValidationValidator";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document
    class(COLUMN_WITHOUT_TYPE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();

    // @ODM\MappedSuperclass
    class(ANNOTATION_DRIVER_TEST_SUPER)
        .attribute("MappedSuperclass", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("protected")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("private")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();

    // @ODM\Document
    class(ANNOTATION_DRIVER_TEST_PARENT)
        .extends(ANNOTATION_DRIVER_TEST_SUPER)
        .attribute("Document", named! {})
        .property(property("foo").attribute("Field", named! { r#type: "string" }))
        .declare();

    // @ODM\Document
    class(ANNOTATION_DRIVER_TEST_CHILD)
        .extends(ANNOTATION_DRIVER_TEST_PARENT)
        .attribute("Document", named! {})
        .property(property("bar").attribute("Field", named! { r#type: "string" }))
        .declare();

    // @ODM\EmbeddedDocument
    // @ODM\ShardKey(keys={"foo"="asc"})
    class(ANNOTATION_DRIVER_EMBEDDED_WITH_SHARD_KEY)
        .attribute("EmbeddedDocument", named! {})
        .attribute("ShardKey", named! { keys: array! { "foo" => "asc" } })
        .property(property("foo").attribute("Field", named! { r#type: "string" }))
        .declare();

    // @ODM\Document(writeConcern="majority")
    class(ANNOTATION_DRIVER_TEST_WRITE_CONCERN_MAJORITY)
        .attribute("Document", named! { writeConcern: "majority" })
        .property(property("id").attribute("Id", named! {}))
        .declare();

    // @ODM\Document(writeConcern=0)
    class(ANNOTATION_DRIVER_TEST_WRITE_CONCERN_UNACKNOWLEDGED)
        .attribute("Document", named! { writeConcern: 0 })
        .property(property("id").attribute("Id", named! {}))
        .declare();

    // @ODM\Validation(validator="wrong")
    class(WRONG_VALUE_FOR_VALIDATION_VALIDATOR)
        .attribute("Validation", named! { validator: "wrong" })
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(ANONYMOUS150)
        .attribute("Document", named! {})
        .attribute("EmbeddedDocument", named! {})
        .declare();
    class(ANONYMOUS162)
        .attribute("Document", named! {})
        .attribute("File", named! {})
        .declare();
    class(ANONYMOUS174)
        .attribute("Document", named! {})
        .attribute("QueryResultDocument", named! {})
        .declare();
    class(ANONYMOUS186)
        .attribute("Document", named! {})
        .attribute("View", named! {})
        .declare();
    class(ANONYMOUS198)
        .attribute("Document", named! {})
        .attribute("MappedSuperclass", named! {})
        .declare();
    class(ANONYMOUS210)
        .attribute("MappedSuperclass", named! {})
        .attribute("Document", named! {})
        .declare();
}

pub fn testFieldInheritance(this: &Case, _: &[Value]) -> R<()> {
    // @TODO: This can be a generic test for all drivers
    let super_value = this
        .dm()
        .call("getClassMetadata", args![ANNOTATION_DRIVER_TEST_SUPER])?;
    let parent = this
        .dm()
        .call("getClassMetadata", args![ANNOTATION_DRIVER_TEST_PARENT])?;
    let child = this
        .dm()
        .call("getClassMetadata", args![ANNOTATION_DRIVER_TEST_CHILD])?;

    assert_false(super_value.call("hasField", args!["id"])?);
    assert_false(super_value.call("hasField", args!["protected"])?);
    assert_true(super_value.call("hasField", args!["private"])?);
    assert_false(super_value.call("isInheritedField", args!["private"])?);
    assert_false(super_value.call("hasField", args!["foo"])?);
    assert_false(super_value.call("hasField", args!["bar"])?);

    assert_array_not_has_key("declared", super_value.get("fieldMappings")?.at("private")?);

    assert_true(parent.call("hasField", args!["id"])?);
    assert_false(parent.call("isInheritedField", args!["id"])?);
    assert_true(parent.call("hasField", args!["protected"])?);
    assert_false(parent.call("isInheritedField", args!["protected"])?);
    assert_true(parent.call("hasField", args!["private"])?);

    // MappedSuperclass fields are never considered "inherited", but the
    // field is still considered "declared" in the MappedSuperclass, since
    // we need its ReflectionProperty to access it. This is a bit weird.
    assert_false(parent.call("isInheritedField", args!["private"])?);
    assert_true(parent.call("hasField", args!["foo"])?);
    assert_false(parent.call("isInheritedField", args!["foo"])?);
    assert_false(parent.call("hasField", args!["bar"])?);

    assert_array_not_has_key("declared", parent.get("fieldMappings")?.at("id")?);
    assert_array_not_has_key("declared", parent.get("fieldMappings")?.at("protected")?);
    assert_equals(
        ANNOTATION_DRIVER_TEST_SUPER,
        parent.get("fieldMappings")?.at("private")?.at("declared")?,
    );
    assert_array_not_has_key("declared", parent.get("fieldMappings")?.at("foo")?);

    assert_true(child.call("hasField", args!["id"])?);
    assert_true(child.call("isInheritedField", args!["id"])?);
    assert_true(child.call("hasField", args!["protected"])?);
    assert_true(child.call("isInheritedField", args!["protected"])?);
    assert_true(child.call("hasField", args!["private"])?);
    assert_true(child.call("isInheritedField", args!["private"])?);
    assert_true(child.call("hasField", args!["foo"])?);
    assert_true(child.call("isInheritedField", args!["foo"])?);
    assert_true(child.call("hasField", args!["bar"])?);
    assert_false(child.call("isInheritedField", args!["bar"])?);

    assert_equals(
        ANNOTATION_DRIVER_TEST_PARENT,
        child.get("fieldMappings")?.at("id")?.at("declared")?,
    );
    assert_equals(
        ANNOTATION_DRIVER_TEST_PARENT,
        child
            .get("fieldMappings")?
            .at("protected")?
            .at("declared")?,
    );
    assert_equals(
        ANNOTATION_DRIVER_TEST_SUPER,
        child.get("fieldMappings")?.at("private")?.at("declared")?,
    );
    assert_equals(
        ANNOTATION_DRIVER_TEST_PARENT,
        child.get("fieldMappings")?.at("foo")?.at("declared")?,
    );
    Ok(())
}

pub fn testLoadMetadataForNonDocumentThrowsException(this: &Case, _: &[Value]) -> R<()> {
    let cm = new(CLASS_METADATA, args!["stdClass"])?;
    let annotation_driver = this.call("loadDriver", &[])?;
    expect_exception(MAPPING_EXCEPTION).thrown_by(|| {
        annotation_driver.call("loadMetadataForClass", args!["stdClass", cm])?;
        Ok(())
    })?;
    Ok(())
}

pub fn testColumnWithMissingTypeDefaultsToString(this: &Case, _: &[Value]) -> R<()> {
    let cm = new(CLASS_METADATA, args![COLUMN_WITHOUT_TYPE])?;
    let annotation_driver = this.call("loadDriver", &[])?;

    annotation_driver.call("loadMetadataForClass", args![STD_CLASS, cm])?;
    assert_equals("id", cm.get("fieldMappings")?.at("id")?.at("type")?);
    Ok(())
}

pub fn testGetAllClassNamesReturnsAlreadyLoadedClassesIfAppropriate(
    this: &Case,
    _: &[Value],
) -> R<()> {
    assert_true(class_exists(args![CMS_USER])?);
    let annotation_driver = loadDriverForCMSDocuments(this, &[])?;
    let classes = annotation_driver.call("getAllClassNames", &[])?;

    assert_contains(CMS_USER, &classes);
    Ok(())
}

pub fn testGetClassNamesReturnsOnlyTheAppropriateClasses(this: &Case, _: &[Value]) -> R<()> {
    let extraneous_class_name = COLUMN_WITHOUT_TYPE.to_value();

    let annotation_driver = loadDriverForCMSDocuments(this, &[])?;
    let classes = annotation_driver.call("getAllClassNames", &[])?;

    assert_not_contains(&extraneous_class_name, &classes);
    Ok(())
}

pub fn testEmbeddedClassCantHaveShardKey(this: &Case, _: &[Value]) -> R<()> {
    expect_exception(MAPPING_EXCEPTION)
        .message("Embedded document can't have shard key")
        .thrown_by(|| {
            this.dm().call(
                "getClassMetadata",
                args![ANNOTATION_DRIVER_EMBEDDED_WITH_SHARD_KEY],
            )?;
            Ok(())
        })?;
    Ok(())
}

pub fn testDocumentAnnotationCanSpecifyWriteConcern(this: &Case, _: &[Value]) -> R<()> {
    let mut cm = this.dm().call(
        "getClassMetadata",
        args![ANNOTATION_DRIVER_TEST_WRITE_CONCERN_MAJORITY],
    )?;
    assert_same("majority", cm.get("writeConcern")?);

    cm = this.dm().call(
        "getClassMetadata",
        args![ANNOTATION_DRIVER_TEST_WRITE_CONCERN_UNACKNOWLEDGED],
    )?;
    assert_same(0, cm.get("writeConcern")?);

    cm = this
        .dm()
        .call("getClassMetadata", args![COLUMN_WITHOUT_TYPE])?;
    assert_null(cm.get("writeConcern")?);
    Ok(())
}

pub fn testClassCanBeMappedByOneAbstractDocument(this: &Case, a: &[Value]) -> R<()> {
    let wrong = param(a, 0);
    let message_reg_exp = param(a, 1);
    expect_exception(MAPPING_EXCEPTION)
        .message_matches(&message_reg_exp)
        .thrown_by(|| {
            let cm = new(CLASS_METADATA, args![get_class(args![wrong])?])?;
            let driver = this.call("loadDriver", &[])?;

            driver.call("loadMetadataForClass", args![get_class(args![wrong])?, cm])?;
            Ok(())
        })?;
    Ok(())
}

pub fn provideClassCanBeMappedByOneAbstractDocument(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.value(array![
        // @ODM\Document()
        // @ODM\EmbeddedDocument
        new(ANONYMOUS150, &[])?,
        "/as EmbeddedDocument because it was already mapped as Document\\.$/"
    ]);

    yielded.value(array![
        // @ODM\Document()
        // @ODM\File
        new(ANONYMOUS162, &[])?,
        "/as File because it was already mapped as Document\\.$/"
    ]);

    yielded.value(array![
        // @ODM\Document()
        // @ODM\QueryResultDocument
        new(ANONYMOUS174, &[])?,
        "/as QueryResultDocument because it was already mapped as Document\\.$/"
    ]);

    yielded.value(array![
        // @ODM\Document()
        // @ODM\View
        new(ANONYMOUS186, &[])?,
        "/as View because it was already mapped as Document\\.$/"
    ]);

    yielded.value(array![
        // @ODM\Document()
        // @ODM\MappedSuperclass
        new(ANONYMOUS198, &[])?,
        "/as MappedSuperclass because it was already mapped as Document\\.$/"
    ]);

    yielded.value(array![
        // @ODM\MappedSuperclass()
        // @ODM\Document
        new(ANONYMOUS210, &[])?,
        "/as Document because it was already mapped as MappedSuperclass\\.$/"
    ]);
    Ok(yielded.finish())
}

pub fn testWrongValueForValidationValidatorShouldThrowException(this: &Case, _: &[Value]) -> R<()> {
    let driver = this.call("loadDriver", &[])?;
    let class_metadata = new(CLASS_METADATA, args![WRONG_VALUE_FOR_VALIDATION_VALIDATOR])?;
    expect_exception(MAPPING_EXCEPTION).message(r#"The following schema validation error occurred while parsing the "validator" property of the "Doctrine\ODM\MongoDB\Tests\Mapping\WrongValueForValidationValidator" class: "Got parse error at "w", position 0: "SPECIAL_EXPECTED"" (code 0)."#).thrown_by(|| {
driver.call("loadMetadataForClass", args![class_metadata.get("name")?, class_metadata])?;
Ok(())
})?;
    Ok(())
}

pub fn loadDriverForCMSDocuments(this: &Case, _: &[Value]) -> R {
    let annotation_driver = this.call(
        "loadDriver",
        args![array![format!(
            "{}/../../Documents",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/Tests/Mapping")
        )]],
    )?;

    Ok(annotation_driver.clone())
}

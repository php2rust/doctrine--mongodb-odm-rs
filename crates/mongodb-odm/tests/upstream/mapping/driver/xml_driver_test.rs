//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/XmlDriverTest.php

use crate::php::*;
use crate::upstream::mapping::driver::abstract_driver_test_case;

const XML_DRIVER: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Driver\\XmlDriver";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const USER_CUSTOM_ID_GENERATOR: &str = "TestDocuments\\UserCustomIdGenerator";
const CUSTOM_ID_GENERATOR: &str = "TestDocuments\\CustomIdGenerator";
const USER_NON_STRING_OPTIONS: &str = "TestDocuments\\UserNonStringOptions";
const CLASS_METADATA_REFERENCE_STORE_AS_ID: &str = "id";
const CLASS_METADATA_REFERENCE_STORE_AS_DB_REF: &str = "dbRef";
const INVALID_PARTIAL_FILTER_DOCUMENT: &str = "TestDocuments\\InvalidPartialFilterDocument";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const INVALID_EMBEDDED_DOCUMENT: &str = "TestDocuments\\InvalidEmbeddedDocument";
const WILDCARD_INDEX_DOCUMENT: &str = "TestDocuments\\WildcardIndexDocument";
const ALSO_LOAD_DOCUMENT: &str = "TestDocuments\\AlsoLoadDocument";
const CLASS_METADATA_STORAGE_STRATEGY_SET: &str = "set";
const SCHEMA_VALIDATED_DOCUMENT: &str = "TestDocuments\\SchemaValidatedDocument";
const CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN: &str = "warn";
const CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_MODERATE: &str = "moderate";
const DOCUMENT: &str = "MongoDB\\BSON\\Document";
const SCHEMA_INVALID_DOCUMENT: &str = "TestDocuments\\SchemaInvalidDocument";

/// The classes of the file.
pub fn declare() {
    class(USER_CUSTOM_ID_GENERATOR)
        .property(property("id").protected())
        .declare();
    class(CUSTOM_ID_GENERATOR)
        .property(property("id").protected())
        .declare();
    class(USER_NON_STRING_OPTIONS)
        .property(property("id").protected())
        .property(property("profile").protected())
        .property(property("groups").protected())
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\Driver\\XmlDriverTest",
    set_up: setUp,
    tear_down: abstract_driver_test_case::tearDown,
    ..TestClass::PLAIN
};

fn setUp(this: &Case, _: &[Value]) -> R {
    this.set(
        "driver",
        new(
            XML_DRIVER,
            args![format!(
                "{}/fixtures/xml",
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/Tests/Mapping/Driver"
                )
            )],
        )?,
    )?;
    Ok(Value::Null)
}

#[test]
fn testDriverShouldReturnOptionsForCustomIdGenerator() {
    run(
        &TEST,
        "testDriverShouldReturnOptionsForCustomIdGenerator",
        |this| {
            let class_metadata = new(CLASS_METADATA, args![USER_CUSTOM_ID_GENERATOR])?;
            this.get("driver")?.call(
                "loadMetadataForClass",
                args![USER_CUSTOM_ID_GENERATOR, class_metadata],
            )?;
            assert_equals(
                array! { "fieldName" => "id", "strategy" => "custom", "options" => array! { "class" => CUSTOM_ID_GENERATOR, "someOption" => "some-option" }, "id" => true, "name" => "_id", "type" => "custom_id", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false },
                class_metadata.get("fieldMappings")?.at("id")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testDriverShouldParseNonStringAttributes() {
    run(&TEST, "testDriverShouldParseNonStringAttributes", |this| {
        let class_metadata = new(CLASS_METADATA, args![USER_NON_STRING_OPTIONS])?;
        this.get("driver")?.call(
            "loadMetadataForClass",
            args![USER_NON_STRING_OPTIONS, class_metadata],
        )?;

        let mut profile_mapping = class_metadata.get("fieldMappings")?.at("profile")?;
        assert_same(
            CLASS_METADATA_REFERENCE_STORE_AS_ID,
            profile_mapping.at("storeAs")?,
        );
        assert_true(profile_mapping.at("orphanRemoval")?);

        profile_mapping = class_metadata.get("fieldMappings")?.at("groups")?;
        assert_same(
            CLASS_METADATA_REFERENCE_STORE_AS_DB_REF,
            profile_mapping.at("storeAs")?,
        );
        assert_false(profile_mapping.at("orphanRemoval")?);
        assert_same(0, profile_mapping.at("limit")?);
        assert_same(2, profile_mapping.at("skip")?);
        Ok(())
    });
}

#[test]
fn testInvalidPartialFilterExpressions() {
    run(&TEST, "testInvalidPartialFilterExpressions", |this| {
        let class_metadata = new(CLASS_METADATA, args![INVALID_PARTIAL_FILTER_DOCUMENT])?;
        expect_exception(MAPPING_EXCEPTION)
            .message_matches("#The mapping file .+ is invalid#")
            .thrown_by(|| {
                this.get("driver")?.call(
                    "loadMetadataForClass",
                    args![INVALID_PARTIAL_FILTER_DOCUMENT, class_metadata],
                )?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testInvalidEmbeddedDocument() {
    run(&TEST, "testInvalidEmbeddedDocument", |this| {
        let class_metadata = new(CLASS_METADATA, args![INVALID_EMBEDDED_DOCUMENT])?;
        expect_exception(MAPPING_EXCEPTION)
            .message_matches("#The mapping file .+ is invalid#")
            .thrown_by(|| {
                this.get("driver")?.call(
                    "loadMetadataForClass",
                    args![INVALID_EMBEDDED_DOCUMENT, class_metadata],
                )?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testWildcardIndexName() {
    run(&TEST, "testWildcardIndexName", |this| {
        let class_metadata = new(CLASS_METADATA, args![WILDCARD_INDEX_DOCUMENT])?;
        this.get("driver")?.call(
            "loadMetadataForClass",
            args![WILDCARD_INDEX_DOCUMENT, class_metadata],
        )?;

        assert_same(
            array![
                array! { "keys" => array! { "fieldA.$**" => 1 }, "options" => array! { "name" => "fieldA.$**_1" } }
            ],
            class_metadata.call("getIndexes", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testAlsoLoadFieldMapping() {
    run(&TEST, "testAlsoLoadFieldMapping", |this| {
        let class_metadata = new(CLASS_METADATA, args![ALSO_LOAD_DOCUMENT])?;
        this.get("driver")?.call(
            "loadMetadataForClass",
            args![ALSO_LOAD_DOCUMENT, class_metadata],
        )?;

        assert_equals(
            array! { "fieldName" => "createdAt", "name" => "createdAt", "type" => "date", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET, "also-load" => "createdOn,creation_date", "alsoLoadFields" => array!["createdOn", "creation_date"] },
            class_metadata.get("fieldMappings")?.at("createdAt")?,
        );
        Ok(())
    });
}

#[test]
fn testValidationMapping() {
    run(&TEST, "testValidationMapping", |this| {
        let class_metadata = new(CLASS_METADATA, args![SCHEMA_VALIDATED_DOCUMENT])?;
        this.get("driver")?.call(
            "loadMetadataForClass",
            args![class_metadata.get("name")?, class_metadata],
        )?;
        assert_equals(
            CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN,
            class_metadata.call("getValidationAction", &[])?,
        );
        assert_equals(
            CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_MODERATE,
            class_metadata.call("getValidationLevel", &[])?,
        );
        let expected_validator_json = r#"{
    "$jsonSchema": {
        "required": ["name"],
        "properties": {
            "name": {
                "bsonType": "string",
                "description": "must be a string and is required"
            }
        }
    },
    "$or": [
        { "phone": { "$type": "string" } },
        { "email": { "$regularExpression" : { "pattern": "@mongodb\\.com$", "options": "" } } },
        { "status": { "$in": [ "Unknown", "Incomplete" ] } }
    ]
}"#
        .to_value();
        let expected_validator = call_static(DOCUMENT, "fromJSON", args![expected_validator_json])?
            .call("toPHP", &[])?;
        assert_equals(
            &expected_validator,
            class_metadata.call("getValidator", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testWrongValueForValidationSchemaShouldThrowException() {
    run(
        &TEST,
        "testWrongValueForValidationSchemaShouldThrowException",
        |this| {
            let class_metadata = new(CLASS_METADATA, args![SCHEMA_INVALID_DOCUMENT])?;
            expect_exception(MAPPING_EXCEPTION).message(r#"The following schema validation error occurred while parsing the "schema-validation" property of the "TestDocuments\SchemaInvalidDocument" class: "Got parse error at "w", position 13: "SPECIAL_EXPECTED"" (code 0)."#).thrown_by(|| {
this.get("driver")?.call("loadMetadataForClass", args![class_metadata.get("name")?, class_metadata])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testDriver() {
    run(&TEST, "testDriver", |this| {
        abstract_driver_test_case::testDriver(this, &[])
    });
}

#[test]
fn testPartialFilterExpressions() {
    run(&TEST, "testPartialFilterExpressions", |this| {
        abstract_driver_test_case::testPartialFilterExpressions(this, &[])
    });
}

#[test]
fn testCollectionPrimers() {
    run(&TEST, "testCollectionPrimers", |this| {
        abstract_driver_test_case::testCollectionPrimers(this, &[])
    });
}

#[test]
fn testNullableFieldsMapping() {
    run(&TEST, "testNullableFieldsMapping", |this| {
        abstract_driver_test_case::testNullableFieldsMapping(this, &[])
    });
}

#[test]
fn testEncryptFieldMapping() {
    run(&TEST, "testEncryptFieldMapping", |this| {
        abstract_driver_test_case::testEncryptFieldMapping(this, &[])
    });
}

#[test]
fn testEncryptEmbeddedDocumentMapping() {
    run(&TEST, "testEncryptEmbeddedDocumentMapping", |this| {
        abstract_driver_test_case::testEncryptEmbeddedDocumentMapping(this, &[])
    });
}

#[test]
fn testEncryptQueryRangeTypes() {
    run(&TEST, "testEncryptQueryRangeTypes", |this| {
        abstract_driver_test_case::testEncryptQueryRangeTypes(this, &[])
    });
}

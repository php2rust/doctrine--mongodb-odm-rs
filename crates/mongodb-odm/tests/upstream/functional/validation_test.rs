//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ValidationTest.php

use crate::php::{test_case as base, *};

const SCHEMA_VALIDATED: &str = "Documents\\SchemaValidated";
const DOCUMENT: &str = "MongoDB\\BSON\\Document";
const CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_MODERATE: &str = "moderate";
const CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN: &str = "warn";
const SCHEMA_VALIDATED_UPDATE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SchemaValidatedUpdate";
const CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_STRICT: &str = "strict";
const CLASS_METADATA_SCHEMA_VALIDATION_ACTION_ERROR: &str = "error";

/// The classes of the file.
pub fn declare() {
    class(SCHEMA_VALIDATED_UPDATE)
        .extends(SCHEMA_VALIDATED)
        .attribute("Document", named! { collection: "SchemaValidated" })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ValidationTest",
    ..TestClass::BASE
};

#[test]
fn testCreateUpdateValidatedDocument() {
    run(&TEST, "testCreateUpdateValidatedDocument", |this| {
        base::requireVersion(
            this,
            args![
                base::getServerVersion(this, &[])?,
                "3.6.0",
                "<",
                "MongoDB cannot perform JSON schema validation before version 3.6"
            ],
        )?;

        // Test creation of SchemaValidated collection
        let cm = this
            .dm()
            .call("getClassMetadata", args![SCHEMA_VALIDATED])?;
        this.dm()
            .call("getSchemaManager", &[])?
            .call("createDocumentCollection", args![cm.get("name")?])?;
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
        let mut expected_options = array! { "validator" => expected_validator, "validationLevel" => CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_MODERATE, "validationAction" => CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN };
        let expected_options_json = call_static(DOCUMENT, "fromPHP", args![expected_options])?
            .call("toCanonicalExtendedJSON", &[])?;
        let mut collections = this
            .dm()
            .call("getDocumentDatabase", args![cm.get("name")?])?
            .call("listCollections", &[])?;
        let mut assert_nb = 0.to_value();
        for (_, collection) in collections.each()? {
            if !identical(
                collection.call("getName", &[])?,
                cm.call("getCollection", &[])?,
            ) {
                continue;
            }

            assert_nb = ops::add(&assert_nb.clone(), &Value::Int(1))?;
            let collection_options_json = call_static(
                DOCUMENT,
                "fromPHP",
                args![collection.call("getOptions", &[])?],
            )?
            .call("toCanonicalExtendedJSON", &[])?;
            assert_json_string_equals_json_string(&expected_options_json, &collection_options_json);
        }

        assert_equals(1, &assert_nb);

        // Test updating the same collection, this time removing the validators and resetting to default options
        let cm_updated = this
            .dm()
            .call("getClassMetadata", args![SCHEMA_VALIDATED_UPDATE])?;
        this.dm()
            .call("getSchemaManager", &[])?
            .call("updateDocumentValidator", args![cm_updated.get("name")?])?;

        // We expect the default values set by MongoDB
        // See: https://docs.mongodb.com/manual/reference/command/collMod/#document-validation
        expected_options = array! { "validationLevel" => CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_STRICT, "validationAction" => CLASS_METADATA_SCHEMA_VALIDATION_ACTION_ERROR };
        collections = this
            .dm()
            .call("getDocumentDatabase", args![cm_updated.get("name")?])?
            .call("listCollections", &[])?;
        assert_nb = 0.to_value();
        for (_, collection) in collections.each()? {
            if !identical(
                collection.call("getName", &[])?,
                cm.call("getCollection", &[])?,
            ) {
                continue;
            }

            assert_nb = ops::add(&assert_nb.clone(), &Value::Int(1))?;
            assert_equals(&expected_options, collection.call("getOptions", &[])?);
        }

        assert_equals(1, &assert_nb);
        Ok(())
    });
}

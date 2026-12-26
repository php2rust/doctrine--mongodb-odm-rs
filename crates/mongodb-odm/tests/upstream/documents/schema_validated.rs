//! Upstream: doctrine/mongodb-odm tests/Documents/SchemaValidated.php

use crate::php::*;

const SCHEMA_VALIDATED: &str = "Documents\\SchemaValidated";
const SCHEMA_VALIDATED_VALIDATOR: &str = r#"{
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
}"#;
const CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN: &str = "warn";
const CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_MODERATE: &str = "moderate";

/// The classes of the file.
pub fn declare() {
    class(SCHEMA_VALIDATED)
        .attribute("Document", named! {})
        .attribute("Validation", named! { validator: SCHEMA_VALIDATED_VALIDATOR, action: CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN, level: CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_MODERATE })
        .property(property("id").private()
            .attribute("Id", named! {}))
        .property(property("name").private()
            .attribute("Field", named! { r#type: "string" }))
        .property(property("phone").private()
            .attribute("Field", named! { r#type: "string" }))
        .property(property("email").private()
            .attribute("Field", named! { r#type: "string" }))
        .property(property("status").private()
            .attribute("Field", named! { r#type: "string" }))
        .declare();
}

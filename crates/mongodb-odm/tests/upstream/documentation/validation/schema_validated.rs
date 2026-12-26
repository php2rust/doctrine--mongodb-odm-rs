//! Upstream: doctrine/mongodb-odm tests/Documentation/Validation/SchemaValidated.php

use crate::php::*;

const SCHEMA_VALIDATED: &str = "Documentation\\Validation\\SchemaValidated";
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
const CLASS_METADATA_SCHEMA_VALIDATION_ACTION_ERROR: &str = "error";
const CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_STRICT: &str = "strict";

/// The classes of the file.
pub fn declare() {
    class(SCHEMA_VALIDATED)
        .attribute("Document", named! {})
        .attribute("Validation", named! { validator: SCHEMA_VALIDATED_VALIDATOR, action: CLASS_METADATA_SCHEMA_VALIDATION_ACTION_ERROR, level: CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_STRICT })
        .property(typed_property("id", "string")
            .attribute("Id", named! {}))
        .property(typed_property("name", "string")
            .attribute("Field", named! {}))
        .property(typed_property("phone", "string")
            .attribute("Field", named! {}))
        .property(typed_property("email", "string")
            .attribute("Field", named! {}))
        .property(typed_property("status", "string")
            .attribute("Field", named! {}))
        .declare();
}

//! The schema validation of [`SchemaManager`].
//!
//! Upstream: doctrine/mongodb-odm src/SchemaManager.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};

use super::{SchemaManager, skipped, write_options};
use crate::mongodb_exception;

impl SchemaManager {
    /// `updateValidators($maxTimeMs, $writeConcern)`.
    ///
    /// # Errors
    ///
    /// Those of [`Self::update_document_validator`].
    pub fn update_validators(
        &self,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            if !skipped(&class, true) && !class.read().is_file {
                self.update_document_validator(class.name(), max_time_ms, write_concern)?;
            }
        }
        Ok(())
    }

    /// `updateDocumentValidator($documentName, $maxTimeMs, $writeConcern)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a class without a collection of its
    /// own; what the server refuses.
    pub fn update_document_validator(
        &self,
        document_name: &str,
        max_time_ms: Option<i64>,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, true) || class.read().is_file {
            return Err(mongodb_exception::invalid_argument(
                "Cannot update validators for files, views, mapped super classes, embedded documents or aggregation result documents.",
            ));
        }
        let info = class.read().clone();
        let validator = match info.validator {
            Value::Null => StdClass::object(PhpArray::new()),
            Value::Array(validator) if validator.is_empty() => StdClass::object(PhpArray::new()),
            validator => validator,
        };
        let database = dm.get_document_database(class.name())?;
        if !database
            .list_collections(&PhpArray::new())?
            .iter()
            .any(|existing| existing.name() == info.collection)
        {
            return self.create_document_collection(document_name, max_time_ms, write_concern);
        }
        database.command(
            &Value::Array(php_array! {
                "collMod" => info.collection.as_str(),
                "validator" => validator,
                "validationAction" => info.validation_action.as_str(),
                "validationLevel" => info.validation_level.as_str(),
            }),
            &write_options(max_time_ms, write_concern, PhpArray::new()),
        )?;
        Ok(())
    }
}

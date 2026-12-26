//! Identifier generators (`Doctrine\ODM\MongoDB\Id\*`).
//!
//! Not ported: `UuidGenerator`, `AlnumGenerator` and `SymfonyUuidGenerator`
//! (the `UUID` and `ALNUM` strategies and `uuid` ids).
//!
//! Upstream: doctrine/mongodb-odm src/Id/IdGenerator.php src/Id/AbstractIdGenerator.php src/Id/ObjectIdGenerator.php src/Id/IncrementGenerator.php

use std::fmt;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, object, php_array};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::ObjectId;

use crate::document_manager::DocumentManager;
use crate::util;

/// `IdGenerator`.
pub trait IdGenerator: Send + Sync + fmt::Debug {
    /// `generate($dm, $document)`: the new identifier.
    fn generate(&self, dm: &DocumentManager, document: &Object) -> Result<Value, Thrown>;
}

/// `ObjectIdGenerator`: `new ObjectId()`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ObjectIdGenerator;

impl IdGenerator for ObjectIdGenerator {
    fn generate(&self, _dm: &DocumentManager, _document: &Object) -> Result<Value, Thrown> {
        Ok(ObjectId::generate().object())
    }
}

/// `IncrementGenerator`: a counter per collection, kept in
/// `doctrine_increment_ids`.
#[derive(Debug, Clone)]
pub struct IncrementGenerator {
    collection: Option<String>,
    key: Option<String>,
    starting_id: i64,
}

impl Default for IncrementGenerator {
    fn default() -> Self {
        Self {
            collection: None,
            key: None,
            starting_id: 1,
        }
    }
}

impl IncrementGenerator {
    /// `setCollection($collection)`.
    pub fn set_collection(&mut self, collection: impl Into<String>) {
        self.collection = Some(collection.into());
    }

    /// `setKey($key)`.
    pub fn set_key(&mut self, key: impl Into<String>) {
        self.key = Some(key.into());
    }

    /// `setStartingId($startingId)`.
    pub const fn set_starting_id(&mut self, starting_id: i64) {
        self.starting_id = starting_id;
    }
}

impl IdGenerator for IncrementGenerator {
    fn generate(&self, dm: &DocumentManager, document: &Object) -> Result<Value, Thrown> {
        let class_name = document.class();
        let db = dm.get_document_database(class_name)?;
        let key = match self.key.as_deref().filter(|k| !k.is_empty() && *k != "0") {
            Some(key) => key.to_owned(),
            None => dm
                .get_document_collection(class_name)?
                .collection_name()
                .to_owned(),
        };
        let collection_name = self
            .collection
            .as_deref()
            .filter(|c| !c.is_empty() && *c != "0")
            .unwrap_or("doctrine_increment_ids");
        let collection = db.get_collection(collection_name, &PhpArray::new())?;

        let query = php_array! {
            "_id" => key.as_str(),
            "current_id" => php_array! { "$exists" => true },
        };
        let update = php_array! { "$inc" => php_array! { "current_id" => 1_i64 } };
        let options = php_array! { "upsert" => false, "returnDocument" => 2_i64 };
        let result = collection.find_one_and_update(
            &Value::Array(query),
            &Value::Array(update),
            &options,
        )?;

        if result.is_null() {
            let query = php_array! { "_id" => key.as_str() };
            let update = php_array! { "$inc" => php_array! { "current_id" => self.starting_id } };
            let options = php_array! { "upsert" => true, "returnDocument" => 2_i64 };
            collection.find_one_and_update(
                &Value::Array(query),
                &Value::Array(update),
                &options,
            )?;
            return Ok(Value::Int(self.starting_id));
        }

        let result = object::to_array(&result);
        Ok(match util::get(&result, "current_id") {
            Value::Null => Value::Int(self.starting_id),
            current => current,
        })
    }
}

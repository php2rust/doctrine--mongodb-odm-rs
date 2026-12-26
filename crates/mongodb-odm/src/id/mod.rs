//! Identifier generators (`Doctrine\ODM\MongoDB\Id\*`).
//!
//! PHP makes the generator of the `CUSTOM` strategy from its class name.
//! Here a program registers that class with [`register_generator`].
//!
//! Upstream: doctrine/mongodb-odm src/Id/IdGenerator.php src/Id/AbstractIdGenerator.php src/Id/ObjectIdGenerator.php src/Id/AutoGenerator.php src/Id/IncrementGenerator.php

mod alnum_generator;
mod symfony_uuid_generator;
mod uuid_generator;

use std::any::Any;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, LazyLock, RwLock};

pub use alnum_generator::AlnumGenerator;
use php2rs_compatibility_tools::value::{
    Object, PhpArray, PhpObject, Thrown, Value, object, ops, php_array,
};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::ObjectId;
pub use symfony_uuid_generator::SymfonyUuidGenerator;
pub use uuid_generator::UuidGenerator;

use crate::document_manager::DocumentManager;
use crate::poison::IgnorePoison;
use crate::util;

/// `IdGenerator`.
pub trait IdGenerator: Any + Send + Sync + fmt::Debug {
    /// The PHP class (`$generator::class`).
    fn class(&self) -> &str;

    /// `$generator->set$name($value)` for an option of the `CUSTOM`
    /// strategy: `false` for a generator without this setter.
    fn set_option(&mut self, name: &str, value: &Value) -> Result<bool, Thrown> {
        let _ = (name, value);
        Ok(false)
    }

    /// The properties, as `serialize()` writes them.
    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    /// `generate($dm, $document)`: the new identifier.
    fn generate(&self, dm: &DocumentManager, document: &Object) -> Result<Value, Thrown>;
}

/// A generator as a PHP object (`$metadata->idGenerator`).
#[derive(Debug)]
#[expect(
    clippy::disallowed_types,
    reason = "the metadata shares its generator with PHP code"
)]
pub struct GeneratorObject(pub Arc<dyn IdGenerator>);

impl PhpObject for GeneratorObject {
    fn class(&self) -> &str {
        self.0.class()
    }

    fn properties(&self) -> PhpArray {
        self.0.properties()
    }

    fn instance_of(&self, class: &str) -> bool {
        class.eq_ignore_ascii_case(self.class())
            || class.eq_ignore_ascii_case("Doctrine\\ODM\\MongoDB\\Id\\IdGenerator")
    }
}

/// `new $class()` of a registered generator.
pub type Constructor = fn() -> Box<dyn IdGenerator>;

static GENERATORS: LazyLock<RwLock<HashMap<String, Constructor>>> = LazyLock::new(RwLock::default);

/// Declares the class of a generator, for the `CUSTOM` strategy.
pub fn register_generator(class: &str, constructor: Constructor) {
    GENERATORS
        .write()
        .ignore_poison()
        .insert(class.to_ascii_lowercase(), constructor);
}

/// `new $class()`: `None` for a class that is not a registered generator.
pub(crate) fn new_generator(class: &str) -> Option<Box<dyn IdGenerator>> {
    let constructor = GENERATORS
        .read()
        .ignore_poison()
        .get(&class.trim_start_matches('\\').to_ascii_lowercase())
        .copied()?;
    Some(constructor())
}

/// `ObjectIdGenerator` (and the deprecated `AutoGenerator`): `new
/// ObjectId()`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ObjectIdGenerator;

impl ObjectIdGenerator {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Id\\ObjectIdGenerator";
}

/// `AutoGenerator` (deprecated upstream).
pub type AutoGenerator = ObjectIdGenerator;

impl IdGenerator for ObjectIdGenerator {
    fn class(&self) -> &str {
        Self::CLASS
    }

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
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Id\\IncrementGenerator";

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
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn set_option(&mut self, name: &str, value: &Value) -> Result<bool, Thrown> {
        match name.to_ascii_lowercase().as_str() {
            "collection" => self.set_collection(util::lossy(value)?),
            "key" => self.set_key(util::lossy(value)?),
            "startingid" => self.set_starting_id(ops::to_int(value)),
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn properties(&self) -> PhpArray {
        php_array! {
            "\0*\0collection" => util::nullable(self.collection.as_deref()),
            "\0*\0key" => util::nullable(self.key.as_deref()),
            "\0*\0startingId" => self.starting_id,
        }
    }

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

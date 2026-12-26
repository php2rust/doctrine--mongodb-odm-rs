//! The sharding of [`SchemaManager`].
//!
//! Upstream: doctrine/mongodb-odm src/SchemaManager.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};

use super::{SchemaManager, write_options};
use crate::{hydrator, mongodb_exception, util};

/// `CODE_SHARDING_ALREADY_INITIALIZED`.
const SHARDING_ALREADY_INITIALIZED: i64 = 23;

/// Is it a `RuntimeException` of the driver?
fn is_driver_runtime_exception(thrown: &Thrown) -> bool {
    thrown
        .class
        .strip_prefix("MongoDB\\Driver\\Exception\\")
        .is_some_and(|class| !matches!(class, "InvalidArgumentException" | "LogicException"))
}

impl SchemaManager {
    /// `ensureSharding($writeConcern)`.
    ///
    /// # Errors
    ///
    /// Those of [`Self::ensure_document_sharding`].
    pub fn ensure_sharding(&self, write_concern: Option<&Value>) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            let skip = {
                let info = class.read();
                info.is_mapped_superclass || !info.is_sharded()
            };
            if !skip {
                self.ensure_document_sharding(class.name(), write_concern)?;
            }
        }
        Ok(())
    }

    /// `ensureDocumentSharding($documentName, $writeConcern)`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` when the server refuses.
    pub fn ensure_document_sharding(
        &self,
        document_name: &str,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        let class = self.dm()?.get_class_metadata(document_name)?;
        if !class.read().is_sharded() || self.collection_is_sharded(document_name)? {
            return Ok(());
        }
        self.enable_sharding_for_db_by_document_name(document_name)?;
        self.run_shard_collection_command(document_name, write_concern)
            .map_err(|e| {
                if is_driver_runtime_exception(&e) {
                    mongodb_exception::failed_to_ensure_document_sharding(
                        document_name,
                        &e.message.to_string_lossy(),
                    )
                } else {
                    e
                }
            })
    }

    /// `enableShardingForDbByDocumentName($documentName)`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` when the server refuses.
    pub fn enable_sharding_for_db_by_document_name(
        &self,
        document_name: &str,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let database = dm.get_document_database(document_name)?;
        let name = database.database_name();
        let admin = dm.get_client().get_database("admin", &PhpArray::new())?;
        match admin.command(
            &Value::Array(php_array! { "enableSharding" => name }),
            &PhpArray::new(),
        ) {
            // Don't throw an exception if sharding is already enabled; there's
            // just no other way to check this.
            Err(e) if e.code == SHARDING_ALREADY_INITIALIZED => Ok(()),
            Err(e) if is_driver_runtime_exception(&e) => Err(
                mongodb_exception::failed_to_enable_sharding(name, &e.message.to_string_lossy()),
            ),
            answer => answer.map(|_| ()),
        }
    }

    /// `runShardCollectionCommand($documentName, $writeConcern)`.
    #[expect(
        clippy::significant_drop_tightening,
        reason = "what the guard gives is used to the end"
    )]
    fn run_shard_collection_command(
        &self,
        document_name: &str,
        write_concern: Option<&Value>,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        let database = dm.get_document_database(document_name)?;
        let mut key = PhpArray::new();
        let command = {
            let info = class.read();
            for (field, order) in &util::array(&info.shard_key, "keys") {
                let field = util::key_string(field);
                let name = match info.field_mapping(&field) {
                    None => field,
                    Some(mapping) => {
                        let name = util::string(mapping, "name").unwrap_or_default();
                        if info.is_single_valued_reference(&field) {
                            let store_as = util::string(mapping, "storeAs").unwrap_or_default();
                            hydrator::get_reference_field_name(&store_as, &name)
                        } else {
                            name
                        }
                    }
                };
                key.insert(Key::from(name.as_str()), order.clone());
            }
            php_array! {
                "shardCollection" => format!("{}.{}", database.database_name(), info.collection),
                "key" => key,
            }
        };
        dm.get_client()
            .get_database("admin", &PhpArray::new())?
            .command(
                &Value::Array(write_options(None, write_concern, command)),
                &PhpArray::new(),
            )?;
        Ok(())
    }

    /// `collectionIsSharded($documentName)`.
    fn collection_is_sharded(&self, document_name: &str) -> Result<bool, Thrown> {
        let dm = self.dm()?;
        let collection = dm.get_class_metadata(document_name)?.get_collection();
        let database = dm.get_document_database(document_name)?;
        let filter = php_array! { "name" => collection.as_str() };
        if database
            .list_collections(&php_array! { "filter" => filter })?
            .is_empty()
        {
            return Ok(false);
        }
        let stats = database
            .command(
                &Value::Array(php_array! { "collstats" => collection.as_str() }),
                &PhpArray::new(),
            )?
            .to_array()?;
        Ok(match stats.first() {
            Some(Value::Array(stats)) => util::get(stats, "sharded").is_truthy(),
            _ => false,
        })
    }
}

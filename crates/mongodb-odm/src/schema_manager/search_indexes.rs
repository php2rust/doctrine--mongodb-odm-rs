//! The search indexes of [`SchemaManager`].
//!
//! Upstream: doctrine/mongodb-odm src/SchemaManager.php

use std::thread;
use std::time::{Duration, Instant};

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::exception::SEARCH_NOT_SUPPORTED_EXCEPTION;

use super::{SchemaManager, skipped};
use crate::mapping::class_metadata::ClassMetadata;
use crate::{mongodb_exception, schema_exception, util};

/// The options that make the search indexes PHP arrays.
///
/// The `typeMap` option can be removed when the bug is fixed in the minimum
/// required version: <https://jira.mongodb.org/browse/PHPLIB-1548>.
fn array_type_map() -> PhpArray {
    php_array! { "typeMap" => php_array! { "root" => "array" } }
}

/// `$collection->listSearchIndexes($options)`, as arrays.
fn list(collection: &Collection, options: &PhpArray) -> Result<Vec<PhpArray>, Thrown> {
    Ok(collection
        .list_search_indexes(options)?
        .values()?
        .into_iter()
        .filter_map(|index| match index {
            Value::Array(index) => Some(index),
            _ => None,
        })
        .collect())
}

/// `array_column($indexes, 'name')`.
fn names(indexes: &[PhpArray]) -> Vec<String> {
    indexes
        .iter()
        .filter_map(|index| util::string(index, "name"))
        .collect()
}

impl SchemaManager {
    /// `createSearchIndexes()`.
    ///
    /// # Errors
    ///
    /// Those of [`Self::create_document_search_indexes`].
    pub fn create_search_indexes(&self) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            if !skipped(&class, true) {
                self.create_document_search_indexes(class.name())?;
            }
        }
        Ok(())
    }

    /// `waitForSearchIndexes($classNames, $maxTimeMs, $waitTimeMs)`: waits
    /// until all search and vector indexes of the classes are queryable;
    /// `None` is all mapped classes.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a time that is not positive;
    /// `SchemaException` when an index does not exist; `MongoDBException`
    /// when the time is over.
    pub fn wait_for_search_indexes(
        &self,
        class_names: Option<&[&str]>,
        max_time_ms: i64,
        wait_time_ms: i64,
    ) -> Result<(), Thrown> {
        let positive = |name: &str, value: i64| {
            u64::try_from(value)
                .ok()
                .filter(|value| *value > 0)
                .map(Duration::from_millis)
                .ok_or_else(|| {
                    mongodb_exception::invalid_argument(format!(
                        "${name} must be a positive number of milliseconds."
                    ))
                })
        };
        let max_time = positive("maxTimeMs", max_time_ms)?;
        let wait_time = positive("waitTimeMs", wait_time_ms)?;
        let dm = self.dm()?;
        let classes = match class_names {
            None => self.all_metadata()?,
            Some(names) => names
                .iter()
                .map(|name| dm.get_class_metadata(name))
                .collect::<Result<_, _>>()?,
        };
        let mut to_check: Vec<(String, Vec<String>)> = classes
            .iter()
            .map(|class| (class.name().to_owned(), names(&class.read().search_indexes)))
            .filter(|(_, indexes)| !indexes.is_empty())
            .collect();
        let start = Instant::now();
        while !to_check.is_empty() {
            if start.elapsed() > max_time {
                let classes: Vec<&str> = to_check.iter().map(|(class, _)| class.as_str()).collect();
                return Err(mongodb_exception::new(format!(
                    "Timed out waiting for search indexes to become queryable after {max_time_ms} ms. Search indexes are not ready for the following class(es): {}",
                    classes.join(", ")
                )));
            }
            for (class, indexes) in &mut to_check {
                let mut options = array_type_map();
                let wanted = PhpArray::list(indexes.iter().map(|name| Value::from(name.as_str())));
                options.insert(
                    "filter",
                    php_array! { "name" => php_array! { "$in" => wanted } }.into(),
                );
                let found = list(&dm.get_document_collection(class)?, &options)?;
                let existing = names(&found);
                let missing: Vec<String> = indexes
                    .iter()
                    .filter(|name| !existing.contains(name))
                    .cloned()
                    .collect();
                if !missing.is_empty() {
                    return Err(schema_exception::missing_search_index(class, &missing));
                }
                *indexes = found
                    .iter()
                    .filter(|index| !util::get(index, "queryable").is_truthy())
                    .filter_map(|index| util::string(index, "name"))
                    .collect();
            }
            to_check.retain(|(_, indexes)| !indexes.is_empty());
            if !to_check.is_empty() {
                thread::sleep(wait_time);
            }
        }
        Ok(())
    }

    /// `createDocumentSearchIndexes($documentName)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a class without a collection of its
    /// own; `SchemaException` when the server did not create an index; what
    /// the server refuses.
    pub fn create_document_search_indexes(&self, document_name: &str) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, true) {
            return Err(mongodb_exception::invalid_argument(
                "Cannot create search indexes for mapped super classes, embedded documents, query result documents, or views.",
            ));
        }
        let indexes = self.prepare_search_indexes(&class)?;
        if indexes.is_empty() {
            return Ok(());
        }
        let defined = names(&indexes);
        let created = dm
            .get_document_collection(class.name())?
            .create_search_indexes(
                &PhpArray::list(indexes.into_iter().map(Value::Array)),
                &PhpArray::new(),
            )?;
        // createSearchIndexes builds indexes asynchronously but still
        // reports the names of created indexes. Report an error if any
        // defined names were not created.
        let unprocessed: Vec<String> = defined
            .into_iter()
            .filter(|name| !created.contains(name))
            .collect();
        if unprocessed.is_empty() {
            Ok(())
        } else {
            Err(schema_exception::missing_search_index(
                class.name(),
                &unprocessed,
            ))
        }
    }

    /// `updateSearchIndexes()`: search indexes not defined in the metadata
    /// are deleted.
    ///
    /// # Errors
    ///
    /// Those of [`Self::update_document_search_indexes`].
    pub fn update_search_indexes(&self) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            if !skipped(&class, true) {
                self.update_document_search_indexes(class.name())?;
            }
        }
        Ok(())
    }

    /// `updateDocumentSearchIndexes($documentName)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a class without a collection of its
    /// own; what the server refuses.
    pub fn update_document_search_indexes(&self, document_name: &str) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, true) {
            return Err(mongodb_exception::invalid_argument(
                "Cannot update search indexes for mapped super classes, embedded documents, query result documents, or views.",
            ));
        }
        let indexes = self.prepare_search_indexes(&class)?;
        let collection = dm.get_document_collection(class.name())?;
        let defined = names(&indexes);
        let existing = match list(&collection, &array_type_map()) {
            Ok(existing) => names(&existing),
            // If no search indexes are defined and the server doesn't support
            // search indexes, there's nothing for us to do here.
            Err(e) if defined.is_empty() && is_search_not_supported(&e) => return Ok(()),
            Err(e) => return Err(e),
        };
        for name in existing.iter().filter(|name| !defined.contains(name)) {
            collection.drop_search_index(name, &PhpArray::new())?;
        }
        for index in &indexes {
            collection.update_search_index(
                &util::string(index, "name").unwrap_or_default(),
                &util::get(index, "definition"),
                &PhpArray::new(),
            )?;
        }
        Ok(())
    }

    /// `deleteSearchIndexes()`.
    ///
    /// # Errors
    ///
    /// Those of [`Self::delete_document_search_indexes`].
    pub fn delete_search_indexes(&self) -> Result<(), Thrown> {
        for class in self.all_metadata()? {
            if !skipped(&class, true) {
                self.delete_document_search_indexes(class.name())?;
            }
        }
        Ok(())
    }

    /// `deleteDocumentSearchIndexes($documentName)`: a server without
    /// search indexes has none to remove.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a class without a collection of its
    /// own; what the server refuses.
    pub fn delete_document_search_indexes(&self, document_name: &str) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let class = dm.get_class_metadata(document_name)?;
        if skipped(&class, true) {
            return Err(mongodb_exception::invalid_argument(
                "Cannot delete search indexes for mapped super classes, embedded documents, query result documents, or views.",
            ));
        }
        let collection = dm.get_document_collection(class.name())?;
        let existing = match list(&collection, &array_type_map()) {
            Ok(existing) => names(&existing),
            Err(e) if is_search_not_supported(&e) => return Ok(()),
            Err(e) => return Err(e),
        };
        for name in existing {
            collection.drop_search_index(&name, &PhpArray::new())?;
        }
        Ok(())
    }

    /// `prepareSearchIndexes($class)`: the definitions with the names that
    /// the fields have in the database.
    fn prepare_search_indexes(&self, class: &ClassMetadata) -> Result<Vec<PhpArray>, Thrown> {
        let persister = self
            .dm()?
            .get_unit_of_work()
            .get_document_persister(class.name())?;
        let database_name = |field: &str| -> Result<String, Thrown> {
            let key = persister.prepare_field_name(field)?;
            Ok(class
                .read()
                .field_mapping(&key)
                .and_then(|mapping| util::string(mapping, "name"))
                .unwrap_or(key))
        };
        let indexes = class.read().search_indexes.clone();
        let mut prepared = Vec::with_capacity(indexes.len());
        for index in indexes {
            let mut definition = util::array(&index, "definition");
            if let Value::Array(fields) = util::get(&definition, "fields") {
                // Vector Search Index, field names in 'path' parameter
                let mut new_fields = Vec::with_capacity(fields.len());
                for field in fields.values() {
                    let mut field = field.clone();
                    let field = util::make_array(&mut field);
                    let path = util::string(field, "path").unwrap_or_default();
                    field.insert("path", database_name(&path)?.into());
                    new_fields.push(Value::Array(field.clone()));
                }
                definition.insert("fields", PhpArray::list(new_fields).into());
            } else if let Value::Array(mut mappings) = util::get(&definition, "mappings")
                && let Value::Array(fields) = util::get(&mappings, "fields")
            {
                // Search Index with fields mappings, field names as keys
                let mut new_fields = PhpArray::new();
                for (name, field) in &fields {
                    let name = database_name(&util::key_string(name))?;
                    new_fields.insert(Key::from(name.as_str()), field.clone());
                }
                mappings.insert("fields", new_fields.into());
                definition.insert("mappings", mappings.into());
            }
            prepared.push(php_array! {
                "type" => util::get(&index, "type"),
                "name" => util::get(&index, "name"),
                "definition" => definition,
            });
        }
        Ok(prepared)
    }
}

/// `SearchNotSupportedException`, or `isSearchIndexCommandException($e)`:
/// the server does not support search indexes.
fn is_search_not_supported(e: &Thrown) -> bool {
    if e.class == SEARCH_NOT_SUPPORTED_EXCEPTION {
        return true;
    }
    let message = e.message.to_string_lossy();
    match e.code {
        115 | 31_082 | 6_047_401 | 7_501_001 => true,
        59 => [
            "createSearchIndexes",
            "updateSearchIndex",
            "dropSearchIndex",
        ]
        .iter()
        .any(|command| {
            ["command", "cmd"].iter().any(|word| {
                message == format!("no such {word}: '{command}'")
                    || message == format!("no such {word}: {command}")
            })
        }),
        40_324 => ["listSearchIndexes", "search", "searchMeta", "vectorSearch"]
            .iter()
            .any(|stage| {
                message == format!("Unrecognized pipeline stage name: '${stage}'")
                    || message == format!("Unrecognized pipeline stage name: ${stage}")
            }),
        _ => false,
    }
}

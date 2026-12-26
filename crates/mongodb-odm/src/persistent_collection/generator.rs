//! The generator of the persistent collections' classes.
//!
//! There is no PHP code to write in this port: a [`PersistentCollection`]
//! has the name of the class that upstream generates, and answers the calls
//! of the methods of the mapping's `collectionClass` as that class does.
//!
//! [`PersistentCollection`]: super::PersistentCollection
//!
//! Upstream: doctrine/mongodb-odm src/PersistentCollection/PersistentCollectionGenerator.php src/PersistentCollection/DefaultPersistentCollectionGenerator.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;

use super::exception;

/// `PersistentCollectionGenerator`.
pub trait PersistentCollectionGenerator: fmt::Debug + Send + Sync {
    /// `loadClass($collectionClass, $autoGenerate)`: the name of the
    /// persistent collection's class.
    ///
    /// # Errors
    ///
    /// `PersistentCollectionException` without a directory or a namespace.
    fn load_class(&self, collection_class: &str, auto_generate: i64) -> Result<String, Thrown>;

    /// `generateClass($class, $dir)`.
    ///
    /// # Errors
    ///
    /// When the class cannot be generated.
    fn generate_class(&self, class: &str, dir: &str) -> Result<(), Thrown>;
}

/// `DefaultPersistentCollectionGenerator`.
#[derive(Debug, Clone, Default)]
pub struct DefaultPersistentCollectionGenerator {
    collection_dir: String,
    collection_namespace: String,
}

impl DefaultPersistentCollectionGenerator {
    /// `new DefaultPersistentCollectionGenerator($collectionDir,
    /// $collectionNs)`.
    pub fn new(collection_dir: &str, collection_namespace: &str) -> Self {
        Self {
            collection_dir: collection_dir.to_owned(),
            collection_namespace: collection_namespace.to_owned(),
        }
    }
}

impl PersistentCollectionGenerator for DefaultPersistentCollectionGenerator {
    fn load_class(&self, collection_class: &str, _auto_generate: i64) -> Result<String, Thrown> {
        if self.collection_dir.is_empty() {
            return Err(exception::directory_required());
        }
        if self.collection_namespace.is_empty() {
            return Err(exception::namespace_required());
        }
        Ok(format!(
            "{}\\{}Persistent",
            self.collection_namespace,
            collection_class.replace('\\', "")
        ))
    }

    /// Nothing to write.
    fn generate_class(&self, _class: &str, _dir: &str) -> Result<(), Thrown> {
        Ok(())
    }
}

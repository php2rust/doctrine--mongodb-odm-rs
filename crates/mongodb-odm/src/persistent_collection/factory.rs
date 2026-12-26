//! The factories of persistent collections.
//!
//! Upstream: doctrine/mongodb-odm src/PersistentCollection/PersistentCollectionFactory.php src/PersistentCollection/AbstractPersistentCollectionFactory.php src/PersistentCollection/DefaultPersistentCollectionFactory.php

#![expect(clippy::disallowed_types, reason = "the document manager is shared")]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown};
use php2rs_doctrine_collections::object::ArrayCollectionObject;
use php2rs_doctrine_persistence::php_reflection::ReflectionClass;

use super::PersistentCollection;
use crate::document_manager::DocumentManager;
use crate::util;

/// `PersistentCollectionFactory`.
pub trait PersistentCollectionFactory: fmt::Debug + Send + Sync {
    /// `create($dm, $mapping, $coll)`: the persistent collection of a field,
    /// around `collection` or a new, empty one.
    ///
    /// # Errors
    ///
    /// When the collection's class cannot be made.
    fn create(
        &self,
        dm: &Arc<DocumentManager>,
        mapping: &PhpArray,
        collection: Option<Object>,
    ) -> Result<Arc<PersistentCollection>, Thrown>;
}

/// `AbstractPersistentCollectionFactory`: a factory that makes the
/// collections of the mapping's `collectionClass` in its own way.
pub trait AbstractPersistentCollectionFactory: fmt::Debug + Send + Sync {
    /// `createCollectionClass($collectionClass)`: an empty collection.
    ///
    /// # Errors
    ///
    /// When the class cannot be made.
    fn create_collection_class(&self, collection_class: &str) -> Result<Object, Thrown>;
}

impl<T: AbstractPersistentCollectionFactory> PersistentCollectionFactory for T {
    fn create(
        &self,
        dm: &Arc<DocumentManager>,
        mapping: &PhpArray,
        collection: Option<Object>,
    ) -> Result<Arc<PersistentCollection>, Thrown> {
        let class = util::string(mapping, "collectionClass").filter(|class| !class.is_empty());
        let collection = match (collection, &class) {
            (Some(collection), _) => collection,
            (None, Some(class)) => self.create_collection_class(class)?,
            (None, None) => ArrayCollectionObject::new(PhpArray::new()),
        };
        let Some(class) = class else {
            return Ok(PersistentCollection::new(collection, dm));
        };
        let configuration = dm.get_configuration();
        let class_name = configuration
            .get_persistent_collection_generator()?
            .load_class(
                &class,
                configuration.get_auto_generate_persistent_collection_classes(),
            )?;
        Ok(PersistentCollection::with_class(
            &class_name,
            collection,
            Arc::downgrade(dm),
        ))
    }
}

/// `DefaultPersistentCollectionFactory`: `new $collectionClass()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultPersistentCollectionFactory;

impl AbstractPersistentCollectionFactory for DefaultPersistentCollectionFactory {
    fn create_collection_class(&self, collection_class: &str) -> Result<Object, Thrown> {
        ReflectionClass::new(collection_class)?.new_instance_without_constructor()
    }
}

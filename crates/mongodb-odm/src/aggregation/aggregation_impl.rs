//! `Aggregation`: a pipeline that can run.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Aggregation.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, object, php_array};
use php2rs_mongodb_mongodb::Collection;

use crate::arguments::{Answer, answers};
use crate::document_manager::DocumentManager;
use crate::iterator::{
    CachingIterator, HydratingIterator, IterableResult, ResultIterator, ResultIteratorObject,
    UnrewindableIterator,
};
use crate::mapping::class_metadata::ClassMetadata;
use crate::poison::IgnorePoison;
use crate::unit_of_work::Hints;
use crate::{schema_exception, util};

const CLASS: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Aggregation";

/// `Doctrine\ODM\MongoDB\Aggregation\Aggregation`.
pub struct Aggregation {
    dm: Arc<DocumentManager>,
    class: Option<Arc<ClassMetadata>>,
    collection: Collection,
    pipeline: Mutex<PhpArray>,
    options: PhpArray,
    rewindable: bool,
    iterator: Mutex<Option<Box<dyn ResultIterator>>>,
}

impl fmt::Debug for Aggregation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Aggregation")
            .field("class", &self.class.as_ref().map(|class| class.name()))
            .field("pipeline", &self.pipeline)
            .field("options", &self.options)
            .field("rewindable", &self.rewindable)
            .finish_non_exhaustive()
    }
}

impl Aggregation {
    /// `new Aggregation($dm, $classMetadata, $collection, $pipeline,
    /// $options, $rewindable)`.
    pub fn new(
        dm: Arc<DocumentManager>,
        class: Option<Arc<ClassMetadata>>,
        collection: Collection,
        pipeline: PhpArray,
        options: PhpArray,
        rewindable: bool,
    ) -> Self {
        Self {
            dm,
            class,
            collection,
            pipeline: Mutex::new(pipeline),
            options,
            rewindable,
            iterator: Mutex::default(),
        }
    }

    /// `execute()` and `getIterator()`: runs the pipeline.
    ///
    /// # Errors
    ///
    /// What the driver throws, and `SchemaException` when a search has no
    /// result because its search index does not exist.
    pub fn execute(&self) -> Result<Box<dyn ResultIterator>, Thrown> {
        let mut options = self.options.clone();
        options.insert("cursor", true.into());
        let pipeline = self.pipeline.lock().ignore_poison().clone();
        let cursor = self
            .collection
            .aggregate(&pipeline, &options)?
            .php_iterator();
        let cursor: Box<dyn PhpIterator + Send> = match &self.class {
            Some(class) => Box::new(HydratingIterator::new(
                cursor,
                self.dm.clone(),
                class.clone(),
                Hints::default(),
            )?),
            None => cursor,
        };
        let mut iterator: Box<dyn ResultIterator> = if self.rewindable {
            Box::new(CachingIterator::new(cursor)?)
        } else {
            Box::new(UnrewindableIterator::new(cursor)?)
        };
        self.assert_search_index_exists_for_empty_result(&mut *iterator, &pipeline)?;
        Ok(iterator)
    }

    /// `assertSearchIndexExistsForEmptyResult($iterator)`: a server gives no
    /// result, not an error, for a search without its index.
    fn assert_search_index_exists_for_empty_result(
        &self,
        iterator: &mut dyn ResultIterator,
        pipeline: &PhpArray,
    ) -> Result<(), Thrown> {
        if !iterator.key()?.is_null()
            || !self
                .dm
                .get_configuration()
                .assert_search_index_exists_for_empty_result()
        {
            return Ok(());
        }
        let Some((_, Value::Array(stage))) = pipeline.first() else {
            return Ok(());
        };
        let Some((name, parameters)) = stage.first() else {
            return Ok(());
        };
        if !["$search", "$searchMeta", "$vectorSearch"].contains(&util::key_string(name).as_str()) {
            return Ok(());
        }
        let parameters = object::to_array(parameters);
        let index = util::string(&parameters, "index").unwrap_or_else(|| "default".to_owned());
        let indexes = self.collection.list_search_indexes(&php_array! {
            "filter" => php_array! { "name" => index.as_str() },
        })?;
        if indexes.key()?.is_null() {
            return Err(schema_exception::search_index_not_found(
                &self.collection.namespace(),
                &index,
            ));
        }
        Ok(())
    }

    pub(super) fn execute_value(&self) -> Result<Value, Thrown> {
        self.execute().map(ResultIteratorObject::value)
    }
}

impl IterableResult for Aggregation {
    fn get_iterator(&mut self) -> Result<&mut dyn ResultIterator, Thrown> {
        let iterator = self.execute()?;
        Ok(&mut **self.iterator.get_mut().ignore_poison().insert(iterator))
    }

    /// The first result. As upstream's, the call reads the complete result
    /// this time, and limits the aggregation to one result for later calls.
    fn get_single_result(&self) -> Result<Value, Thrown> {
        let mut iterator = self.execute()?;
        util::push(
            &mut self.pipeline.lock().ignore_poison(),
            php_array! { "$limit" => 1 },
        )?;
        Ok(Some(iterator.current()?)
            .filter(Value::is_truthy)
            .unwrap_or_default())
    }
}

impl PhpObject for Aggregation {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [
            CLASS,
            "IteratorAggregate",
            "Traversable",
            "Doctrine\\ODM\\MongoDB\\Iterator\\IterableResult",
        ]
        .iter()
        .any(|known| known.eq_ignore_ascii_case(class))
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Answer {
        answers!(name, {
            "execute" => self.execute_value(),
            "getIterator" => self.execute_value(),
            "getSingleResult" => self.get_single_result(),
        })
    }
}

impl From<Aggregation> for Value {
    fn from(aggregation: Aggregation) -> Self {
        Self::new_object(aggregation)
    }
}

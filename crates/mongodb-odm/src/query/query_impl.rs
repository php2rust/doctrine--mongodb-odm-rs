//! `Query`: a query that is ready to run on the collection.
//!
//! Upstream: doctrine/mongodb-odm src/Query/Query.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::sync::Arc;
use std::{fmt, slice};

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_mongodb_mongodb::{Collection, DeleteResult, InsertOneResult, UpdateResult};

use super::reference_primer::{Primers, ReferencePrimer};
use crate::document_manager::DocumentManager;
use crate::iterator::{
    CachingIterator, HydratingIterator, IterableResult, PrimingIterator, ResultIterator,
    ResultIteratorObject, SharedIterator, UnrewindableIterator,
};
use crate::mapping::class_metadata::ClassMetadata;
use crate::unit_of_work::Hints;
use crate::{mongodb_exception, util};

/// `Query::TYPE_*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryType {
    /// `TYPE_FIND`.
    Find,
    /// `TYPE_FIND_AND_UPDATE`.
    FindAndUpdate,
    /// `TYPE_FIND_AND_REMOVE`.
    FindAndRemove,
    /// `TYPE_INSERT`.
    Insert,
    /// `TYPE_UPDATE`.
    Update,
    /// `TYPE_REMOVE`.
    Remove,
    /// `TYPE_DISTINCT`.
    Distinct,
    /// `TYPE_COUNT`.
    Count,
}

impl QueryType {
    const ALL: [Self; 8] = [
        Self::Find,
        Self::FindAndUpdate,
        Self::FindAndRemove,
        Self::Insert,
        Self::Update,
        Self::Remove,
        Self::Distinct,
        Self::Count,
    ];

    /// The value of the constant.
    pub const fn number(self) -> i64 {
        match self {
            Self::Find => 1,
            Self::FindAndUpdate => 2,
            Self::FindAndRemove => 3,
            Self::Insert => 4,
            Self::Update => 5,
            Self::Remove => 6,
            Self::Distinct => 9,
            Self::Count => 11,
        }
    }

    /// The type with this value.
    pub fn from_number(number: i64) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.number() == number)
    }
}

/// How a query gives its results.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's options of a query, independent flags"
)]
pub struct QueryOptions {
    /// `$hydrate`: documents, not arrays.
    pub hydrate: bool,
    /// `$refresh`: the documents that are managed get the data.
    pub refresh: bool,
    /// `$primers`.
    pub primers: Primers,
    /// `$readOnly`: the documents are not managed.
    pub read_only: bool,
    /// `$rewindable`: the iterator keeps the results.
    pub rewindable: bool,
}

impl Default for QueryOptions {
    fn default() -> Self {
        Self {
            hydrate: true,
            refresh: false,
            primers: Primers::new(),
            read_only: false,
            rewindable: true,
        }
    }
}

/// What [`Query::execute`] gives.
pub enum QueryResult {
    /// The documents (or arrays) of a find.
    Iterator(Box<dyn ResultIterator>),
    /// The document of a findAndUpdate or a findAndRemove (or `null`), or
    /// the values of a distinct.
    Value(Value),
    /// The number of a count.
    Count(i64),
    /// The result of an insert.
    Insert(InsertOneResult),
    /// The result of an update.
    Update(UpdateResult),
    /// The result of a remove.
    Delete(DeleteResult),
}

impl fmt::Debug for QueryResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Iterator(iterator) => f.debug_tuple("Iterator").field(&iterator.class()).finish(),
            Self::Value(value) => f.debug_tuple("Value").field(value).finish(),
            Self::Count(count) => f.debug_tuple("Count").field(count).finish(),
            Self::Insert(result) => f.debug_tuple("Insert").field(result).finish(),
            Self::Update(result) => f.debug_tuple("Update").field(result).finish(),
            Self::Delete(result) => f.debug_tuple("Delete").field(result).finish(),
        }
    }
}

impl QueryResult {
    /// The iterator, when it is one.
    pub fn into_iterator(self) -> Option<Box<dyn ResultIterator>> {
        match self {
            Self::Iterator(iterator) => Some(iterator),
            _ => None,
        }
    }

    /// The value: a document, an array, a count or `null`.
    pub fn into_value(self) -> Value {
        match self {
            Self::Value(value) => value,
            Self::Count(count) => Value::Int(count),
            _ => Value::Null,
        }
    }

    /// The document, when the value is one.
    pub fn into_object(self) -> Option<Object> {
        match self {
            Self::Value(Value::Object(object)) => Some(object),
            _ => None,
        }
    }
}

/// `Doctrine\ODM\MongoDB\Query\Query`.
#[expect(clippy::struct_field_names, reason = "upstream's name of the property")]
pub struct Query {
    dm: Arc<DocumentManager>,
    class: Arc<ClassMetadata>,
    collection: Collection,
    query: PhpArray,
    options: PhpArray,
    settings: QueryOptions,
    hints: Hints,
    iterator: Option<Box<dyn ResultIterator>>,
    /// The iterator as the PHP object that `getIterator()` gave.
    iterator_object: Option<Value>,
}

impl fmt::Debug for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Query")
            .field("query", &self.query)
            .field("options", &self.options)
            .field("settings", &self.settings)
            .finish_non_exhaustive()
    }
}

impl Clone for Query {
    /// `clone $query`: without the iterator of the results.
    fn clone(&self) -> Self {
        Self {
            dm: self.dm.clone(),
            class: self.class.clone(),
            collection: self.collection.clone(),
            query: self.query.clone(),
            options: self.options.clone(),
            settings: self.settings.clone(),
            hints: self.hints.clone(),
            iterator: None,
            iterator_object: None,
        }
    }
}

impl Query {
    /// `new Query($dm, $class, $collection, $query, $options, $hydrate,
    /// $refresh, $primers, $readOnly, $rewindable)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for an unknown type.
    pub fn new(
        dm: Arc<DocumentManager>,
        class: Arc<ClassMetadata>,
        collection: Collection,
        query: PhpArray,
        options: PhpArray,
        settings: QueryOptions,
    ) -> Result<Self, Thrown> {
        let r#type = util::get(&query, "type");
        if util::int(&query, "type")
            .and_then(QueryType::from_number)
            .is_none()
        {
            return Err(mongodb_exception::invalid_argument(format!(
                "Invalid query type: {}",
                util::to_string(&r#type)?.to_string_lossy()
            )));
        }
        let hints = Hints {
            refresh: settings.refresh,
            read_only: settings.read_only,
            read_preference: util::get(&query, "readPreference").as_object().cloned(),
        };
        Ok(Self {
            dm,
            class,
            collection,
            query,
            options,
            settings,
            hints,
            iterator: None,
            iterator_object: None,
        })
    }

    /// `debug($name)`.
    pub fn debug_part(&self, name: &str) -> Value {
        util::get(&self.query, name)
    }

    /// `getQuery()` and `debug()`: the prepared query.
    pub const fn get_query(&self) -> &PhpArray {
        &self.query
    }

    /// `getClass()`.
    pub const fn get_class(&self) -> &Arc<ClassMetadata> {
        &self.class
    }

    /// `getDocumentManager()`.
    pub const fn get_document_manager(&self) -> &Arc<DocumentManager> {
        &self.dm
    }

    /// `getType()`.
    pub fn get_type(&self) -> QueryType {
        util::int(&self.query, "type")
            .and_then(QueryType::from_number)
            .unwrap_or(QueryType::Find)
    }

    /// `setHydrate($hydrate)`.
    pub const fn set_hydrate(&mut self, hydrate: bool) {
        self.settings.hydrate = hydrate;
    }

    /// `setReadOnly($readOnly)`.
    pub const fn set_read_only(&mut self, read_only: bool) {
        self.hints.read_only = read_only;
    }

    /// `setRefresh($refresh)`.
    pub const fn set_refresh(&mut self, refresh: bool) {
        self.hints.refresh = refresh;
    }

    /// `setRewindable($rewindable)`.
    pub const fn set_rewindable(&mut self, rewindable: bool) {
        self.settings.rewindable = rewindable;
    }

    /// The `readPreference` of the query, when there is one.
    pub(crate) fn set_read_preference(&mut self, read_preference: Option<Object>) {
        if let Some(read_preference) = read_preference {
            self.query
                .insert("readPreference", Value::Object(read_preference.clone()));
            self.hints.read_preference = Some(read_preference);
        }
    }

    /// `execute()`.
    ///
    /// # Errors
    ///
    /// What the driver, or the hydration of the documents, throws.
    pub fn execute(&self) -> Result<QueryResult, Thrown> {
        let results = self.run_query()?;
        if !self.settings.hydrate {
            return Ok(results);
        }
        // If a single document is returned from a findAndModify command and
        // it includes the identifier field, attempt hydration.
        if let QueryResult::Value(Value::Array(data)) = &results
            && matches!(
                self.get_type(),
                QueryType::FindAndUpdate | QueryType::FindAndRemove
            )
            && util::isset(data, "_id")
        {
            let document = self.dm.get_unit_of_work().get_or_create_document(
                self.class.name(),
                data,
                &self.hints,
                None,
            )?;
            let document = Value::Object(document);
            let primer = ReferencePrimer::new(self.dm.clone());
            for (field_name, function) in &self.settings.primers {
                primer.prime_references(
                    &self.class,
                    slice::from_ref(&document),
                    field_name,
                    &self.hints,
                    function.as_ref(),
                )?;
            }
            return Ok(QueryResult::Value(document));
        }
        Ok(results)
    }

    /// `toArray()`.
    ///
    /// # Errors
    ///
    /// As [`IterableResult::get_iterator`].
    #[expect(
        clippy::wrong_self_convention,
        reason = "upstream's name; it reads the iterator"
    )]
    pub fn to_array(&mut self) -> Result<PhpArray, Thrown> {
        self.get_iterator()?.to_array()
    }

    /// `getQueryOptions(...$keys)`: `(PHP name, name of the driver's
    /// option)`; those that are not `null`, after the options of the query.
    fn merged_options(&self, keys: &[(&str, &str)]) -> PhpArray {
        let mut options = self.options.clone();
        // In the order of the query, as `array_intersect_key()` keeps it.
        for (key, value) in self.query.iter() {
            let key = util::key_string(key);
            if let Some((_, name)) = keys.iter().find(|(known, _)| *known == key)
                && !value.is_null()
            {
                options.insert(*name, value.clone());
            }
        }
        options
    }

    fn make_iterator(
        &self,
        cursor: Box<dyn PhpIterator + Send>,
    ) -> Result<Box<dyn ResultIterator>, Thrown> {
        let cursor: Box<dyn PhpIterator + Send> = if self.settings.hydrate {
            Box::new(HydratingIterator::new(
                cursor,
                self.dm.clone(),
                self.class.clone(),
                self.hints.clone(),
            )?)
        } else {
            cursor
        };
        let iterator: Box<dyn ResultIterator> = if self.settings.rewindable {
            Box::new(CachingIterator::new(cursor)?)
        } else {
            Box::new(UnrewindableIterator::new(cursor)?)
        };
        if self.settings.primers.is_empty() {
            return Ok(iterator);
        }
        Ok(Box::new(PrimingIterator::new(
            iterator,
            self.class.clone(),
            ReferencePrimer::new(self.dm.clone()),
            self.settings.primers.clone(),
            self.hints.clone(),
        )))
    }

    fn run_query(&self) -> Result<QueryResult, Thrown> {
        let filter = util::get(&self.query, "query");
        let new_obj = util::get(&self.query, "newObj");
        let pipeline = Some(util::get(&self.query, "pipeline")).filter(|p| !p.is_null());
        let collection = &self.collection;
        Ok(match self.get_type() {
            QueryType::Find => {
                let options = self.merged_options(&[
                    ("select", "projection"),
                    ("sort", "sort"),
                    ("skip", "skip"),
                    ("limit", "limit"),
                    ("readPreference", "readPreference"),
                    ("hint", "hint"),
                ]);
                let cursor = collection.find(&filter, &options)?;
                QueryResult::Iterator(self.make_iterator(cursor.php_iterator())?)
            }
            QueryType::FindAndUpdate => {
                let mut options = self.merged_options(&[
                    ("select", "projection"),
                    ("sort", "sort"),
                    ("upsert", "upsert"),
                ]);
                // `FindOneAndUpdate::RETURN_DOCUMENT_AFTER` and `..._BEFORE`
                let after = util::not_empty(&self.query, "new");
                options.insert("returnDocument", Value::Int(if after { 2 } else { 1 }));
                QueryResult::Value(match pipeline {
                    Some(pipeline) => {
                        collection.find_one_and_update(&filter, &pipeline, &options)?
                    }
                    None if first_key_is_operator(&new_obj) => {
                        collection.find_one_and_update(&filter, &new_obj, &options)?
                    }
                    None => collection.find_one_and_replace(&filter, &new_obj, &options)?,
                })
            }
            QueryType::FindAndRemove => {
                let options = self.merged_options(&[("select", "projection"), ("sort", "sort")]);
                QueryResult::Value(collection.find_one_and_delete(&filter, &options)?)
            }
            QueryType::Insert => {
                QueryResult::Insert(collection.insert_one(&new_obj, &self.options)?)
            }
            QueryType::Update => {
                let multiple = util::not_empty(&self.query, "multiple");
                let options = self.merged_options(&[("upsert", "upsert")]);
                let operators = pipeline.is_some() || first_key_is_operator(&new_obj);
                if !operators && multiple {
                    return Err(mongodb_exception::invalid_argument(
                        "Combining the \"multiple\" option without using an update operator as first operation in a query is not supported.",
                    ));
                }
                let update = pipeline.unwrap_or(new_obj);
                QueryResult::Update(if !operators {
                    collection.replace_one(&filter, &update, &options)?
                } else if multiple {
                    collection.update_many(&filter, &update, &options)?
                } else {
                    collection.update_one(&filter, &update, &options)?
                })
            }
            QueryType::Remove => {
                QueryResult::Delete(collection.delete_many(&filter, &self.options)?)
            }
            QueryType::Distinct => {
                let field = util::string(&self.query, "distinct").unwrap_or_default();
                let options = self.merged_options(&[("readPreference", "readPreference")]);
                QueryResult::Value(Value::Array(
                    collection.distinct(&field, &filter, &options)?,
                ))
            }
            QueryType::Count => {
                let options = self.merged_options(&[
                    ("hint", "hint"),
                    ("limit", "limit"),
                    ("skip", "skip"),
                    ("readPreference", "readPreference"),
                ]);
                QueryResult::Count(collection.count(&filter, &options)?)
            }
        })
    }
}

impl Query {
    /// `getIterator()`, as the PHP object: each call gives the same one.
    ///
    /// # Errors
    ///
    /// What running the query throws.
    pub fn get_iterator_object(&mut self) -> Result<Value, Thrown> {
        if let Some(object) = &self.iterator_object {
            return Ok(object.clone());
        }
        self.get_iterator()?;
        let object = self
            .iterator
            .take()
            .map_or(Value::Null, ResultIteratorObject::value);
        if let Value::Object(iterator) = &object {
            self.iterator = Some(Box::new(SharedIterator(iterator.clone())));
        }
        self.iterator_object = Some(object.clone());
        Ok(object)
    }
}

impl IterableResult for Query {
    fn get_iterator(&mut self) -> Result<&mut dyn ResultIterator, Thrown> {
        let r#type = self.get_type();
        if !matches!(r#type, QueryType::Find | QueryType::Distinct) {
            return Err(Thrown::new(
                "BadMethodCallException",
                format!(
                    "Iterator would not be returned for query type: {}",
                    r#type.number()
                ),
                0,
            ));
        }
        let iterator = match self.iterator.take() {
            Some(iterator) => iterator,
            None => self.execute()?.into_iterator().ok_or_else(|| {
                Thrown::new(
                    "UnexpectedValueException",
                    format!(
                        "Iterator was not returned for query type: {}",
                        r#type.number()
                    ),
                    0,
                )
            })?,
        };
        Ok(&mut **self.iterator.insert(iterator))
    }

    fn get_single_result(&self) -> Result<Value, Thrown> {
        let mut query = self.clone();
        query.query.insert("limit", Value::Int(1));
        let result = query.get_iterator()?.current()?;
        Ok(if result.is_truthy() {
            result
        } else {
            Value::Null
        })
    }
}

/// `isFirstKeyUpdateOperator()`.
fn first_key_is_operator(new_obj: &Value) -> bool {
    matches!(
        new_obj,
        Value::Array(new_obj)
            if matches!(new_obj.first(), Some((Key::Str(key), _)) if key.as_bytes().first() == Some(&b'$'))
    )
}

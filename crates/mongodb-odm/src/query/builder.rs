//! `Builder`: it makes a [`Query`] step by step.
//!
//! The methods return the builder itself, as upstream's. A method that
//! throws in PHP keeps its error here: [`Builder::get_query`] gives it.
//!
//! Upstream: doctrine/mongodb-odm src/Query/Builder.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_collections::SortDirection;
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::ReadPreference;

use super::Expr;
use super::query_impl::{Query, QueryOptions, QueryType};
use super::reference_primer::{Primer, Primers};
use crate::arguments::Arguments;
use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::{
    ClassMetadata, DEFAULT_DISCRIMINATOR_FIELD, INHERITANCE_TYPE_SINGLE_COLLECTION,
};
use crate::{mongodb_exception, util};

/// The `$documentName` of a builder: nothing, a class name, or the class
/// names of documents in the same collection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum DocumentNames {
    /// `null`.
    #[default]
    None,
    /// A class name.
    One(String),
    /// `[$className, ...]`.
    Many(Vec<String>),
}

impl From<&str> for DocumentNames {
    fn from(name: &str) -> Self {
        Self::One(name.to_owned())
    }
}

impl From<Option<&str>> for DocumentNames {
    fn from(name: Option<&str>) -> Self {
        name.map_or(Self::None, Self::from)
    }
}

impl From<&[&str]> for DocumentNames {
    fn from(names: &[&str]) -> Self {
        Self::Many(names.iter().map(|name| (*name).to_owned()).collect())
    }
}

impl<const N: usize> From<[&str; N]> for DocumentNames {
    fn from(names: [&str; N]) -> Self {
        Self::from(names.as_slice())
    }
}

/// The order of a sort: `1`, `'asc'`, `SortDirection`.
fn sort_order(order: &Value) -> Value {
    match order {
        Value::String(order) if order.as_bytes().eq_ignore_ascii_case(b"asc") => Value::Int(1),
        Value::String(_) => Value::Int(-1),
        order => Value::Int(to_int(order)),
    }
}

/// `Doctrine\ODM\MongoDB\Query\Builder`.
#[derive(Clone)]
pub struct Builder {
    dm: Arc<DocumentManager>,
    class: Option<Arc<ClassMetadata>>,
    collection: Option<Collection>,
    current_field: String,
    options: QueryOptions,
    query: PhpArray,
    expr: Expr,
    error: Option<Thrown>,
}

impl fmt::Debug for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Builder")
            .field("query", &self.query)
            .field("expr", &self.expr)
            .field("options", &self.options)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

impl Builder {
    /// `new Builder($dm, $documentName)`.
    pub fn new(dm: &Arc<DocumentManager>, document_name: impl Into<DocumentNames>) -> Self {
        let mut this = Self {
            dm: dm.clone(),
            class: None,
            collection: None,
            current_field: String::new(),
            options: QueryOptions::default(),
            query: PhpArray::new(),
            expr: Expr::new(dm.clone()),
            error: None,
        };
        this.set_type(QueryType::Find);
        this.set_document_name(document_name);
        this
    }

    fn set_type(&mut self, r#type: QueryType) {
        self.query.insert("type", Value::Int(r#type.number()));
    }

    fn option(&mut self, name: &str, value: impl Into<Value>) -> &mut Self {
        self.query.insert(name, value.into());
        self
    }

    /// The error that the first wrong call would have thrown in PHP; the
    /// builder has none then.
    pub fn take_error(&mut self) -> Option<Thrown> {
        self.error.take().or_else(|| self.expr.take_error())
    }

    /// Calls a method of the expression by its PHP name: `None` for an
    /// unknown name, `Ok(None)` for a method that gives the builder itself.
    pub fn call(
        &mut self,
        method: &str,
        arguments: &[Value],
    ) -> Option<Result<Option<Value>, Thrown>> {
        if method.eq_ignore_ascii_case("field") {
            self.field(&Arguments(arguments).string(0));
            return Some(self.take_error().map_or(Ok(None), Err));
        }
        self.expr.call(method, arguments)
    }

    fn fail(&mut self, error: Thrown) {
        self.error.get_or_insert(error);
    }

    /// `count()`.
    pub fn count(&mut self) -> &mut Self {
        self.set_type(QueryType::Count);
        self
    }

    /// `debug()`: the query as it stands.
    pub const fn debug(&self) -> &PhpArray {
        &self.query
    }

    /// `debug($name)`.
    pub fn debug_part(&self, name: &str) -> Value {
        util::get(&self.query, name)
    }

    /// `distinct($field)`.
    pub fn distinct(&mut self, field: &str) -> &mut Self {
        self.set_type(QueryType::Distinct);
        self.option("distinct", field)
    }

    fn project(&mut self, field: Key, value: Value) {
        util::set_path(&mut self.query, &[Key::from("select"), field], value);
    }

    fn project_all<'a>(
        &mut self,
        field_names: impl IntoIterator<Item = &'a str>,
        mode: i64,
    ) -> &mut Self {
        util::sub_array(&mut self.query, &Key::from("select"));
        for name in field_names {
            self.project(Key::from(name), Value::Int(mode));
        }
        self
    }

    /// `exclude($fieldName, ...)`.
    pub fn exclude<'a>(&mut self, field_names: impl IntoIterator<Item = &'a str>) -> &mut Self {
        self.project_all(field_names, 0)
    }

    /// `select($fieldName, ...)`.
    pub fn select<'a>(&mut self, field_names: impl IntoIterator<Item = &'a str>) -> &mut Self {
        self.project_all(field_names, 1)
    }

    /// `expr()`: a new expression of the class.
    pub fn expr(&self) -> Expr {
        let mut expr = Expr::new(self.dm.clone());
        if let Some(class) = &self.class {
            expr.set_class_metadata(class.clone());
        }
        expr
    }

    /// `field($field)`.
    pub fn field(&mut self, field: &str) -> &mut Self {
        field.clone_into(&mut self.current_field);
        self.expr.field(field);
        self
    }

    fn start(&mut self, r#type: QueryType, document_name: impl Into<DocumentNames>) -> &mut Self {
        self.set_document_name(document_name);
        self.set_type(r#type);
        self
    }

    /// `find($documentName)`.
    pub fn find(&mut self, document_name: impl Into<DocumentNames>) -> &mut Self {
        self.start(QueryType::Find, document_name)
    }

    /// `findAndRemove($documentName)`.
    pub fn find_and_remove(&mut self, document_name: impl Into<DocumentNames>) -> &mut Self {
        self.start(QueryType::FindAndRemove, document_name)
    }

    /// `findAndUpdate($documentName)`.
    pub fn find_and_update(&mut self, document_name: impl Into<DocumentNames>) -> &mut Self {
        self.start(QueryType::FindAndUpdate, document_name)
    }

    /// `insert($documentName)`.
    pub fn insert(&mut self, document_name: impl Into<DocumentNames>) -> &mut Self {
        self.start(QueryType::Insert, document_name)
    }

    /// `remove($documentName)`.
    pub fn remove(&mut self, document_name: impl Into<DocumentNames>) -> &mut Self {
        self.start(QueryType::Remove, document_name)
    }

    /// `updateOne($documentName)`.
    pub fn update_one(&mut self, document_name: impl Into<DocumentNames>) -> &mut Self {
        self.start(QueryType::Update, document_name)
            .option("multiple", false)
    }

    /// `updateMany($documentName)`.
    pub fn update_many(&mut self, document_name: impl Into<DocumentNames>) -> &mut Self {
        self.start(QueryType::Update, document_name)
            .option("multiple", true)
    }

    /// `getNewObj()`.
    ///
    /// # Errors
    ///
    /// The error of an earlier method, or what the preparation throws.
    pub fn get_new_obj(&self) -> Result<PhpArray, Thrown> {
        self.expr.get_new_obj()
    }

    /// `getQueryArray()`.
    ///
    /// # Errors
    ///
    /// The error of an earlier method, or what the preparation throws.
    pub fn get_query_array(&self) -> Result<PhpArray, Thrown> {
        self.expr.get_query()
    }

    /// `getQuery()`.
    ///
    /// # Errors
    ///
    /// The error of an earlier method, or what the preparation throws.
    pub fn get_query(&self) -> Result<Query, Thrown> {
        self.get_query_with(PhpArray::new())
    }

    /// `getQuery($options)`: the options are for the driver.
    ///
    /// # Errors
    ///
    /// The error of an earlier method, or what the preparation throws.
    pub fn get_query_with(&self, options: PhpArray) -> Result<Query, Thrown> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        let (Some(class), Some(collection)) = (&self.class, &self.collection) else {
            return Err(mongodb_exception::logic(
                "The query builder has no document class.",
            ));
        };
        let persister = self
            .dm
            .get_unit_of_work()
            .get_document_persister(class.name())?;
        let info = class.read().clone();
        let single_collection = info.inheritance_type == INHERITANCE_TYPE_SINGLE_COLLECTION;
        let discriminator_field = info.discriminator_field.clone().unwrap_or_default();
        let mut query = self.query.clone();

        let criteria = persister.add_discriminator_to_prepared_query(self.expr.get_query()?);
        let criteria = persister.add_filter_to_prepared_query(criteria)?;
        let discriminator = util::get(&criteria, &discriminator_field);
        query.insert("query", Value::Array(criteria));
        query.insert("newObj", Value::Array(self.expr.get_new_obj()?));

        if util::isset(&query, "distinct") {
            let field = util::string(&query, "distinct").unwrap_or_default();
            query.insert(
                "distinct",
                Value::from(persister.prepare_field_name(&field)?),
            );
        }
        if single_collection
            && util::not_empty(&query, "upsert")
            && (!discriminator.is_truthy() || matches!(discriminator, Value::Array(_)))
        {
            return Err(mongodb_exception::invalid_argument(format!(
                "Upsert query that is to be performed on discriminated document does not have single \
                 discriminator. Either not use base class or set '{discriminator_field}' field manually."
            )));
        }
        if util::not_empty(&query, "select") {
            let mut select = persister.prepare_projection(&util::array(&query, "select"))?;
            if self.options.hydrate
                && single_collection
                && !util::isset(&select, &discriminator_field)
                && select.values().any(|mode| matches!(mode, Value::Int(1)))
            {
                select.insert(discriminator_field.as_str(), Value::Int(1));
            }
            query.insert("select", Value::Array(select));
        }
        if util::isset(&query, "sort") {
            let sort = persister.prepare_sort(&util::array(&query, "sort"))?;
            query.insert("sort", Value::Array(sort));
        }
        if let Some(mode) = info.read_preference.filter(|mode| !mode.is_empty())
            && !util::has(&query, "readPreference")
        {
            query.insert(
                "readPreference",
                read_preference(&mode, &info.read_preference_tags)?,
            );
        }
        Query::new(
            self.dm.clone(),
            class.clone(),
            collection.clone(),
            query,
            options,
            self.options.clone(),
        )
    }

    /// `getType()`.
    pub fn get_type(&self) -> Option<QueryType> {
        util::int(&self.query, "type").and_then(QueryType::from_number)
    }

    /// `hint($index)`.
    pub fn hint(&mut self, index: impl Into<Value>) -> &mut Self {
        self.option("hint", index)
    }

    /// `hydrate($bool)`.
    pub const fn hydrate(&mut self, hydrate: bool) -> &mut Self {
        self.options.hydrate = hydrate;
        self
    }

    /// `immortal($bool)`.
    pub fn immortal(&mut self, immortal: bool) -> &mut Self {
        self.option("immortal", immortal)
    }

    /// `limit($limit)`.
    pub fn limit(&mut self, limit: i64) -> &mut Self {
        self.option("limit", limit)
    }

    /// `maxTimeMS($ms)`.
    pub fn max_time_ms(&mut self, ms: i64) -> &mut Self {
        self.option("maxTimeMS", ms)
    }

    /// `pipeline($pipeline)`: the stages of an update with a pipeline; those
    /// of an aggregation builder are its `get_pipeline()`.
    pub fn pipeline(&mut self, pipeline: impl Into<Value>) -> &mut Self {
        if !matches!(
            self.get_type(),
            Some(QueryType::Update | QueryType::FindAndUpdate)
        ) {
            self.fail(Thrown::new(
                "BadMethodCallException",
                "The pipeline() method can only be used with update or findAndUpdate queries.",
                0,
            ));
            return self;
        }
        let pipeline = pipeline.into();
        let stages = pipeline
            .as_object()
            .filter(|object| object.class() == "Doctrine\\ODM\\MongoDB\\Aggregation\\Builder")
            .and_then(|builder| builder.call_method("getPipeline", &[]));
        match stages {
            None => self.option("pipeline", pipeline),
            Some(Ok(stages)) => self.option("pipeline", stages),
            Some(Err(thrown)) => {
                self.fail(thrown);
                self
            }
        }
    }

    /// `None` takes the current field out; `Some(None)` is the default primer.
    #[expect(clippy::option_option, reason = "both levels have a meaning")]
    fn set_primer(&mut self, primer: Option<Option<Primer>>) -> &mut Self {
        let field = self.current_field.clone();
        let primers: &mut Primers = &mut self.options.primers;
        let place = primers.iter().position(|(name, _)| *name == field);
        match (place, primer) {
            (Some(place), Some(primer)) => primers[place].1 = primer,
            (Some(place), None) => {
                primers.remove(place);
            }
            (None, Some(primer)) => primers.push((field, primer)),
            (None, None) => {}
        }
        self
    }

    /// `prime($bool)`: whether the query loads the references of the
    /// current field too, in one query for each class.
    pub fn prime(&mut self, prime: bool) -> &mut Self {
        self.set_primer(prime.then_some(None))
    }

    /// `prime($callable)`: the function that loads the references of the
    /// current field.
    pub fn prime_with(&mut self, primer: Primer) -> &mut Self {
        self.set_primer(Some(Some(primer)))
    }

    /// `readOnly($bool)`.
    pub const fn read_only(&mut self, read_only: bool) -> &mut Self {
        self.options.read_only = read_only;
        self
    }

    /// `refresh($bool)`.
    pub const fn refresh(&mut self, refresh: bool) -> &mut Self {
        self.options.refresh = refresh;
        self
    }

    /// `returnNew($bool)`.
    pub fn return_new(&mut self, return_new: bool) -> &mut Self {
        self.refresh(true).option("new", return_new)
    }

    /// `selectElemMatch($fieldName, $expression)`.
    pub fn select_elem_match(
        &mut self,
        field_name: &str,
        expression: impl Into<Value>,
    ) -> &mut Self {
        let mut expression = expression.into();
        if let Some(expr) = Expr::of(&expression) {
            match expr.get_query() {
                Ok(query) => expression = Value::Array(query),
                Err(error) => {
                    self.fail(error);
                    return self;
                }
            }
        }
        self.project(
            Key::from(field_name),
            Value::Array(php_array! { "$elemMatch" => expression }),
        );
        self
    }

    /// `selectMeta($fieldName, $metaDataKeyword)`.
    pub fn select_meta(&mut self, field_name: &str, meta_data_keyword: &str) -> &mut Self {
        self.project(
            Key::from(field_name),
            Value::Array(php_array! { "$meta" => meta_data_keyword }),
        );
        self
    }

    /// `selectSlice($fieldName, $countOrSkip, $limit)`.
    pub fn select_slice(
        &mut self,
        field_name: &str,
        count_or_skip: i64,
        limit: Option<i64>,
    ) -> &mut Self {
        let slice = limit.map_or(Value::Int(count_or_skip), |limit| {
            Value::Array(PhpArray::list([
                Value::Int(count_or_skip),
                Value::Int(limit),
            ]))
        });
        self.project(
            Key::from(field_name),
            Value::Array(php_array! { "$slice" => slice }),
        );
        self
    }

    /// `set($value, $atomic)`; an insert never uses `$set`.
    pub fn set(&mut self, value: impl Into<Value>, atomic: bool) -> &mut Self {
        let atomic = atomic && self.get_type() != Some(QueryType::Insert);
        self.expr.set(value, atomic);
        self
    }

    /// `setReadPreference($readPreference)`.
    pub fn set_read_preference(&mut self, read_preference: ReadPreference) -> &mut Self {
        self.option("readPreference", read_preference.object())
    }

    /// `setRewindable($rewindable)`.
    pub const fn set_rewindable(&mut self, rewindable: bool) -> &mut Self {
        self.options.rewindable = rewindable;
        self
    }

    /// `setQueryArray($query)`.
    pub fn set_query_array(&mut self, query: PhpArray) -> &mut Self {
        self.expr.set_query(query);
        self
    }

    /// `skip($skip)`.
    pub fn skip(&mut self, skip: i64) -> &mut Self {
        self.option("skip", skip)
    }

    /// `snapshot($bool)`.
    pub fn snapshot(&mut self, snapshot: bool) -> &mut Self {
        self.option("snapshot", snapshot)
    }

    /// `sort($fieldName, $order)`.
    pub fn sort(&mut self, field_name: &str, order: impl Into<Value>) -> &mut Self {
        let mut fields = PhpArray::new();
        fields.insert(field_name, order.into());
        self.sort_by(&fields)
    }

    /// `sort($fieldName, $order)` with a `SortDirection`.
    pub fn sort_direction(&mut self, field_name: &str, order: SortDirection) -> &mut Self {
        self.sort(
            field_name,
            match order {
                SortDirection::Ascending => 1,
                SortDirection::Descending => -1,
            },
        )
    }

    /// `sort($fields)`: `[$fieldName => $order]`.
    pub fn sort_by(&mut self, fields: &PhpArray) -> &mut Self {
        let sort = util::sub_array(&mut self.query, &Key::from("sort"));
        for (field, order) in fields.iter() {
            sort.insert(field.clone(), sort_order(order));
        }
        self
    }

    /// `sortMeta($fieldName, $metaDataKeyword)`.
    pub fn sort_meta(&mut self, field_name: &str, meta_data_keyword: &str) -> &mut Self {
        // It's possible that the field is already projected without the
        // $meta operator. We don't want to overwrite it.
        if !util::isset(&util::array(&self.query, "select"), field_name) {
            self.select_meta(field_name, meta_data_keyword);
        }
        util::set_path(
            &mut self.query,
            &[Key::from("sort"), Key::from(field_name)],
            Value::Array(php_array! { "$meta" => meta_data_keyword }),
        );
        self
    }

    /// `upsert($bool)`.
    pub fn upsert(&mut self, upsert: bool) -> &mut Self {
        self.option("upsert", upsert)
    }

    fn get_discriminator_values(&self, class_names: &[String]) -> Result<PhpArray, Thrown> {
        let mut values = PhpArray::new();
        let mut collections = PhpArray::new();
        for class_name in class_names {
            let class = self.dm.get_class_metadata(class_name)?;
            let value = class.read().discriminator_value.clone();
            values
                .push(value.map_or(Value::Null, |value| value.to_value()))
                .map_err(|error| mongodb_exception::runtime(error.to_string()))?;
            let database = self.dm.get_document_database(class_name)?;
            let key = format!("{}.{}", database.database_name(), class.get_collection());
            collections.insert(key.as_str(), Value::Bool(true));
        }
        if collections.len() > 1 {
            return Err(mongodb_exception::invalid_argument(
                "Documents involved are not all mapped to the same database collection.",
            ));
        }
        Ok(values)
    }

    /// `setDocumentName($documentName)`.
    fn set_document_name(&mut self, document_name: impl Into<DocumentNames>) {
        if let Err(error) = self.try_set_document_name(document_name.into()) {
            self.fail(error);
        }
    }

    fn try_set_document_name(&mut self, document_name: DocumentNames) -> Result<(), Thrown> {
        let name = match document_name {
            DocumentNames::None => return Ok(()),
            DocumentNames::One(name) => name,
            DocumentNames::Many(names) => {
                let name = names.first().cloned().unwrap_or_default();
                let info = self.dm.get_class_metadata(&name)?.read().clone();
                let field = info
                    .discriminator_field
                    .unwrap_or_else(|| DEFAULT_DISCRIMINATOR_FIELD.to_owned());
                let mut values = self.get_discriminator_values(&names)?;
                // If a defaultDiscriminatorValue is set and it is among the
                // discriminators being queried, add NULL to the list
                if let Some(default) = info.default_discriminator_value.filter(|d| !d.is_empty())
                    && values.values().any(|value| {
                        !value.is_null()
                            && util::to_string(value)
                                .is_ok_and(|value| value.as_bytes() == default.as_bytes())
                    })
                {
                    values = PhpArray::list(values.values().cloned().chain([Value::Null]));
                }
                self.field(&field).r#in(&values);
                name
            }
        };
        let class = self.dm.get_class_metadata(&name)?;
        self.collection = Some(self.dm.get_document_collection(&name)?);
        // Expr also needs to know
        self.expr.set_class_metadata(class.clone());
        self.class = Some(class);
        Ok(())
    }

    /// `addToSet($valueOrExpression)` of the expression ([`Expr`]).
    pub fn add_to_set(&mut self, value_or_expression: impl Into<Value>) -> &mut Self {
        self.expr.add_to_set(value_or_expression);
        self
    }

    /// `all($values)` of the expression ([`Expr`]).
    pub fn all(&mut self, values: PhpArray) -> &mut Self {
        self.expr.all(values);
        self
    }

    /// `bitAnd($value)` of the expression ([`Expr`]).
    pub fn bit_and(&mut self, value: i64) -> &mut Self {
        self.expr.bit_and(value);
        self
    }

    /// `bitOr($value)` of the expression ([`Expr`]).
    pub fn bit_or(&mut self, value: i64) -> &mut Self {
        self.expr.bit_or(value);
        self
    }

    /// `bitsAllClear($value)` of the expression ([`Expr`]).
    pub fn bits_all_clear(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.bits_all_clear(value);
        self
    }

    /// `bitsAllSet($value)` of the expression ([`Expr`]).
    pub fn bits_all_set(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.bits_all_set(value);
        self
    }

    /// `bitsAnyClear($value)` of the expression ([`Expr`]).
    pub fn bits_any_clear(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.bits_any_clear(value);
        self
    }

    /// `bitsAnySet($value)` of the expression ([`Expr`]).
    pub fn bits_any_set(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.bits_any_set(value);
        self
    }

    /// `bitXor($value)` of the expression ([`Expr`]).
    pub fn bit_xor(&mut self, value: i64) -> &mut Self {
        self.expr.bit_xor(value);
        self
    }

    /// `caseSensitive($caseSensitive)` of the expression ([`Expr`]).
    pub fn case_sensitive(&mut self, case_sensitive: bool) -> &mut Self {
        self.expr.case_sensitive(case_sensitive);
        self
    }

    /// `comment($comment)` of the expression ([`Expr`]).
    pub fn comment(&mut self, comment: &str) -> &mut Self {
        self.expr.comment(comment);
        self
    }

    /// `currentDate($type)` of the expression ([`Expr`]).
    pub fn current_date(&mut self, r#type: &str) -> &mut Self {
        self.expr.current_date(r#type);
        self
    }

    /// `diacriticSensitive($diacriticSensitive)` of the expression ([`Expr`]).
    pub fn diacritic_sensitive(&mut self, diacritic_sensitive: bool) -> &mut Self {
        self.expr.diacritic_sensitive(diacritic_sensitive);
        self
    }

    /// `elemMatch($expression)` of the expression ([`Expr`]).
    pub fn elem_match(&mut self, expression: impl Into<Value>) -> &mut Self {
        self.expr.elem_match(expression);
        self
    }

    /// `equals($value)` of the expression ([`Expr`]).
    pub fn equals(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.equals(value);
        self
    }

    /// `exists($bool)` of the expression ([`Expr`]).
    pub fn exists(&mut self, exists: bool) -> &mut Self {
        self.expr.exists(exists);
        self
    }

    /// `geoIntersects($geometry)` of the expression ([`Expr`]).
    pub fn geo_intersects(&mut self, geometry: impl Into<Value>) -> &mut Self {
        self.expr.geo_intersects(geometry);
        self
    }

    /// `geoWithin($geometry)` of the expression ([`Expr`]).
    pub fn geo_within(&mut self, geometry: impl Into<Value>) -> &mut Self {
        self.expr.geo_within(geometry);
        self
    }

    /// `geoWithinBox($x1, $y1, $x2, $y2)` of the expression ([`Expr`]).
    pub fn geo_within_box(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) -> &mut Self {
        self.expr.geo_within_box(x1, y1, x2, y2);
        self
    }

    /// `geoWithinCenter($x, $y, $radius)` of the expression ([`Expr`]).
    pub fn geo_within_center(&mut self, x: f64, y: f64, radius: f64) -> &mut Self {
        self.expr.geo_within_center(x, y, radius);
        self
    }

    /// `geoWithinCenterSphere($x, $y, $radius)` of the expression ([`Expr`]).
    pub fn geo_within_center_sphere(&mut self, x: f64, y: f64, radius: f64) -> &mut Self {
        self.expr.geo_within_center_sphere(x, y, radius);
        self
    }

    /// `gt($value)` of the expression ([`Expr`]).
    pub fn gt(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.gt(value);
        self
    }

    /// `gte($value)` of the expression ([`Expr`]).
    pub fn gte(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.gte(value);
        self
    }

    /// `in($values)` of the expression ([`Expr`]).
    pub fn r#in(&mut self, values: &PhpArray) -> &mut Self {
        self.expr.r#in(values);
        self
    }

    /// `inc($value)` of the expression ([`Expr`]).
    pub fn inc(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.inc(value);
        self
    }

    /// `includesReferenceTo($document)` of the expression ([`Expr`]).
    pub fn includes_reference_to(&mut self, document: &Object) -> &mut Self {
        self.expr.includes_reference_to(document);
        self
    }

    /// `language($language)` of the expression ([`Expr`]).
    pub fn language(&mut self, language: &str) -> &mut Self {
        self.expr.language(language);
        self
    }

    /// `lt($value)` of the expression ([`Expr`]).
    pub fn lt(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.lt(value);
        self
    }

    /// `lte($value)` of the expression ([`Expr`]).
    pub fn lte(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.lte(value);
        self
    }

    /// `max($value)` of the expression ([`Expr`]).
    pub fn max(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.max(value);
        self
    }

    /// `min($value)` of the expression ([`Expr`]).
    pub fn min(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.min(value);
        self
    }

    /// `mod($divisor, $remainder)` of the expression ([`Expr`]).
    pub fn r#mod(&mut self, divisor: impl Into<Value>, remainder: impl Into<Value>) -> &mut Self {
        self.expr.r#mod(divisor, remainder);
        self
    }

    /// `mul($value)` of the expression ([`Expr`]).
    pub fn mul(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.mul(value);
        self
    }

    /// `near($x, $y, $minDistance, $maxDistance)` of the expression ([`Expr`]).
    pub fn near(
        &mut self,
        x: impl Into<Value>,
        y: impl Into<Value>,
        min_distance: Option<f64>,
        max_distance: Option<f64>,
    ) -> &mut Self {
        self.expr.near(x, y, min_distance, max_distance);
        self
    }

    /// `nearSphere($x, $y, $minDistance, $maxDistance)` of the expression ([`Expr`]).
    pub fn near_sphere(
        &mut self,
        x: impl Into<Value>,
        y: impl Into<Value>,
        min_distance: Option<f64>,
        max_distance: Option<f64>,
    ) -> &mut Self {
        self.expr.near_sphere(x, y, min_distance, max_distance);
        self
    }

    /// `not($valueOrExpression)` of the expression ([`Expr`]).
    pub fn not(&mut self, value_or_expression: impl Into<Value>) -> &mut Self {
        self.expr.not(value_or_expression);
        self
    }

    /// `notEqual($value)` of the expression ([`Expr`]).
    pub fn not_equal(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.not_equal(value);
        self
    }

    /// `notIn($values)` of the expression ([`Expr`]).
    pub fn not_in(&mut self, values: &PhpArray) -> &mut Self {
        self.expr.not_in(values);
        self
    }

    /// `popFirst()` of the expression ([`Expr`]).
    pub fn pop_first(&mut self) -> &mut Self {
        self.expr.pop_first();
        self
    }

    /// `popLast()` of the expression ([`Expr`]).
    pub fn pop_last(&mut self) -> &mut Self {
        self.expr.pop_last();
        self
    }

    /// `pull($valueOrExpression)` of the expression ([`Expr`]).
    pub fn pull(&mut self, value_or_expression: impl Into<Value>) -> &mut Self {
        self.expr.pull(value_or_expression);
        self
    }

    /// `pullAll($values)` of the expression ([`Expr`]).
    pub fn pull_all(&mut self, values: PhpArray) -> &mut Self {
        self.expr.pull_all(values);
        self
    }

    /// `push($valueOrExpression)` of the expression ([`Expr`]).
    pub fn push(&mut self, value_or_expression: impl Into<Value>) -> &mut Self {
        self.expr.push(value_or_expression);
        self
    }

    /// `range($start, $end)` of the expression ([`Expr`]).
    pub fn range(&mut self, start: impl Into<Value>, end: impl Into<Value>) -> &mut Self {
        self.expr.range(start, end);
        self
    }

    /// `references($document)` of the expression ([`Expr`]).
    pub fn references(&mut self, document: &Object) -> &mut Self {
        self.expr.references(document);
        self
    }

    /// `rename($name)` of the expression ([`Expr`]).
    pub fn rename(&mut self, name: &str) -> &mut Self {
        self.expr.rename(name);
        self
    }

    /// `setNewObj($newObj)` of the expression ([`Expr`]).
    pub fn set_new_obj(&mut self, new_obj: PhpArray) -> &mut Self {
        self.expr.set_new_obj(new_obj);
        self
    }

    /// `setOnInsert($value)` of the expression ([`Expr`]).
    pub fn set_on_insert(&mut self, value: impl Into<Value>) -> &mut Self {
        self.expr.set_on_insert(value);
        self
    }

    /// `size($size)` of the expression ([`Expr`]).
    pub fn size(&mut self, size: i64) -> &mut Self {
        self.expr.size(size);
        self
    }

    /// `text($search)` of the expression ([`Expr`]).
    pub fn text(&mut self, search: &str) -> &mut Self {
        self.expr.text(search);
        self
    }

    /// `type($type)` of the expression ([`Expr`]).
    pub fn r#type(&mut self, r#type: impl Into<Value>) -> &mut Self {
        self.expr.r#type(r#type);
        self
    }

    /// `unsetField()` of the expression ([`Expr`]).
    pub fn unset_field(&mut self) -> &mut Self {
        self.expr.unset_field();
        self
    }

    /// `where($javascript)` of the expression ([`Expr`]).
    pub fn r#where(&mut self, javascript: impl Into<Value>) -> &mut Self {
        self.expr.r#where(javascript);
        self
    }

    /// `addAnd(...)` of the expression ([`Expr`]).
    pub fn add_and(&mut self, values: impl IntoIterator<Item = impl Into<Value>>) -> &mut Self {
        self.expr.add_and(values);
        self
    }

    /// `addNor(...)` of the expression ([`Expr`]).
    pub fn add_nor(&mut self, values: impl IntoIterator<Item = impl Into<Value>>) -> &mut Self {
        self.expr.add_nor(values);
        self
    }

    /// `addOr(...)` of the expression ([`Expr`]).
    pub fn add_or(&mut self, values: impl IntoIterator<Item = impl Into<Value>>) -> &mut Self {
        self.expr.add_or(values);
        self
    }

    /// `geoWithinPolygon(...)` of the expression ([`Expr`]).
    pub fn geo_within_polygon(
        &mut self,
        values: impl IntoIterator<Item = impl Into<Value>>,
    ) -> &mut Self {
        self.expr.geo_within_polygon(values);
        self
    }
}

/// `new ReadPreference($mode, $tags)`.
pub fn read_preference(mode: &str, tags: &PhpArray) -> Result<Value, Thrown> {
    Ok(ReadPreference::with_options(mode, Some(tags), &PhpArray::new())?.object())
}

//! `Builder`: the aggregation pipeline, stage by stage.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Builder.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, Thrown, Value, object, php_array,
};
use php2rs_mongodb_mongodb::Collection;

use super::aggregation_impl::Aggregation;
use super::expr::Expr;
use super::stage::{
    AddFields, AddFieldsState, AnyStage, Bucket, BucketAuto, BucketAutoState, BucketState,
    CollStats, CollStatsState, Count, CountState, Densify, DensifyState, Facet, FacetState, Fill,
    FillState, GeoNear, GeoNearState, GraphLookup, GraphLookupState, Group, GroupState, IndexStats,
    IndexStatsState, Limit, LimitState, Lookup, LookupState, MatchStage, MatchState, Merge,
    MergeState, Out, OutState, Project, ProjectState, Redact, RedactState, ReplaceRoot,
    ReplaceRootState, ReplaceWith, ReplaceWithState, Sample, SampleState, Search, SearchState, Set,
    SetState, SetWindowFields, SetWindowFieldsState, Skip, SkipState, Sort, SortByCount,
    SortByCountState, SortState, Stage, StageState, UnionWith, UnionWithState, UnsetStage,
    UnsetState, Unwind, UnwindState, VectorSearch, VectorSearchState, shared_of, stage_value,
};
use crate::arguments::{Answer, Arguments, IntoAnswer, answers};
use crate::document_manager::DocumentManager;
use crate::iterator::ResultIterator;
use crate::mapping::class_metadata::ClassMetadata;
use crate::persisters::document_persister::DocumentPersister;
use crate::poison::IgnorePoison;
use crate::{deprecation, iterator, query, util};

const CLASS: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Builder";

/// `Doctrine\ODM\MongoDB\Aggregation\Builder`.
#[derive(Clone)]
pub struct Builder(Arc<BuilderObject>);

struct BuilderObject {
    dm: Arc<DocumentManager>,
    class: Arc<ClassMetadata>,
    collection: Collection,
    state: Mutex<State>,
    this: Weak<Self>,
}

struct State {
    hydration_class: Option<String>,
    stages: Vec<Entry>,
    rewindable: bool,
    error: Option<Thrown>,
}

/// A stage of the pipeline.
#[derive(Clone)]
enum Entry {
    Stage(Arc<dyn AnyStage>),
    /// An object with a method `getExpression`.
    Object(Object),
}

impl Entry {
    fn expression(&self, builder: &Builder) -> Result<Option<Value>, Thrown> {
        let object = match self {
            Self::Stage(stage) => {
                return Ok(stage.expression(builder)?.map(Value::Array));
            }
            Self::Object(object) => object,
        };
        object.call_method("getExpression", &[]).map_or_else(
            || Err(undefined_method(object.class(), "getExpression")),
            |expression| expression.map(|e| Some(e).filter(|e| !e.is_null())),
        )
    }
}

fn undefined_method(class: &str, method: &str) -> Thrown {
    Thrown::new(
        "Error",
        format!("Call to undefined method {class}::{method}()"),
        0,
    )
}

impl fmt::Debug for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl fmt::Debug for BuilderObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.state.lock().ignore_poison();
        f.debug_struct("Builder")
            .field("class", &self.class.name())
            .field("hydration_class", &state.hydration_class)
            .field("stages", &state.stages.len())
            .field("rewindable", &state.rewindable)
            .finish_non_exhaustive()
    }
}

impl Builder {
    /// `new Builder($dm, $documentName)`.
    ///
    /// # Errors
    ///
    /// For a class that is not a document.
    pub fn new(dm: &Arc<DocumentManager>, document_name: &str) -> Result<Self, Thrown> {
        let class = dm.get_class_metadata(document_name)?;
        let collection = dm.get_document_collection(document_name)?;
        Ok(Self(Arc::new_cyclic(|this| BuilderObject {
            dm: dm.clone(),
            class,
            collection,
            state: Mutex::new(State {
                hydration_class: None,
                stages: Vec::new(),
                rewindable: true,
                error: None,
            }),
            this: this.clone(),
        })))
    }

    /// The builder behind a value, when it is one.
    pub fn of(value: &Value) -> Option<Self> {
        value
            .as_object()?
            .downcast_ref::<BuilderObject>()?
            .this
            .upgrade()
            .map(Self)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().ignore_poison()
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub(super) fn dm(&self) -> &Arc<DocumentManager> {
        &self.0.dm
    }

    pub(super) fn class(&self) -> &Arc<ClassMetadata> {
        &self.0.class
    }

    /// `getDocumentPersister()`.
    pub(super) fn persister(&self) -> Result<Arc<DocumentPersister>, Thrown> {
        self.persister_of(&self.0.class)
    }

    pub(super) fn persister_of(
        &self,
        class: &ClassMetadata,
    ) -> Result<Arc<DocumentPersister>, Thrown> {
        self.0
            .dm
            .get_unit_of_work()
            .get_document_persister(class.name())
    }

    /// `addStage($stage)`: adds a stage with this data, and gives it.
    pub fn add<S: StageState>(&self, data: S) -> Stage<S> {
        let stage = Stage::new(self, data);
        self.state().stages.push(Entry::Stage(stage.shared()));
        stage
    }

    /// `addStage($stage)`: adds a stage that exists, or an object with a
    /// method `getExpression`.
    pub fn add_stage(&self, stage: impl Into<Value>) -> &Self {
        let stage = stage.into();
        let entry = match shared_of(&stage) {
            Some(shared) => Entry::Stage(shared),
            None => match stage {
                Value::Object(object) => Entry::Object(object),
                other => {
                    self.state().error.get_or_insert_with(|| {
                        Thrown::new(
                            "TypeError",
                            format!(
                                "{CLASS}::addStage(): Argument #1 ($stage) must be of type Doctrine\\ODM\\MongoDB\\Aggregation\\Stage, {} given",
                                other.debug_type()
                            ),
                            0,
                        )
                    });
                    return self;
                }
            },
        };
        self.state().stages.push(entry);
        self
    }

    /// `addFields()`: adds a `$addFields` stage.
    pub fn add_fields(&self) -> AddFields {
        self.add(AddFieldsState::new(self))
    }

    /// `bucket()`: adds a `$bucket` stage.
    pub fn bucket(&self) -> Bucket {
        self.add(BucketState::new(self))
    }

    /// `bucketAuto()`: adds a `$bucketAuto` stage.
    pub fn bucket_auto(&self) -> BucketAuto {
        self.add(BucketAutoState::new(self))
    }

    /// `collStats()`: adds a `$collStats` stage.
    pub fn coll_stats(&self) -> CollStats {
        self.add(CollStatsState::default())
    }

    /// `count($fieldName)`: adds a `$count` stage.
    pub fn count(&self, field_name: &str) -> Count {
        self.add(CountState::new(field_name))
    }

    /// `densify($fieldName)`: adds a `$densify` stage.
    pub fn densify(&self, field_name: &str) -> Densify {
        self.add(DensifyState::new(field_name))
    }

    /// `expr()`: a new expression for the class of the builder.
    pub fn expr(&self) -> Expr {
        Expr::new(self.0.dm.clone(), self.0.class.clone())
    }

    /// `facet()`: adds a `$facet` stage.
    pub fn facet(&self) -> Facet {
        self.add(FacetState::default())
    }

    /// `fill()`: adds a `$fill` stage.
    pub fn fill(&self) -> Fill {
        self.add(FillState::default())
    }

    /// `geoNear($x, $y)`: adds a `$geoNear` stage. `x` can be a point; then
    /// `y` is `Value::Null`.
    pub fn geo_near(&self, x: impl Into<Value>, y: impl Into<Value>) -> GeoNear {
        self.add(GeoNearState::new(self)).near(x, y)
    }

    /// `execute($options)`: the iterator of [`Self::get_aggregation`]. The
    /// method is deprecated upstream.
    ///
    /// # Errors
    ///
    /// As [`Self::get_aggregation`], and what the driver throws.
    pub fn execute(&self, options: PhpArray) -> Result<Box<dyn ResultIterator>, Thrown> {
        execute_is_deprecated()?;
        self.get_aggregation(options)?.execute()
    }

    /// `getAggregation($options)`.
    ///
    /// # Errors
    ///
    /// As [`Self::get_pipeline`], and for a hydration class that is not a
    /// document.
    pub fn get_aggregation(&self, options: PhpArray) -> Result<Aggregation, Thrown> {
        let (hydration_class, rewindable) = {
            let state = self.state();
            (state.hydration_class.clone(), state.rewindable)
        };
        let class = hydration_class
            .filter(|class| !class.is_empty())
            .map(|class| self.0.dm.get_class_metadata(&class))
            .transpose()?;
        Ok(Aggregation::new(
            self.0.dm.clone(),
            class,
            self.0.collection.clone(),
            PhpArray::list(self.get_pipeline()?),
            options,
            rewindable,
        ))
    }

    /// `getPipeline()`: the stages, with the discriminator and the criteria
    /// of the enabled filters in the first one.
    ///
    /// # Errors
    ///
    /// What a method that built a stage threw, and `OutOfRangeException`
    /// without a stage.
    pub fn get_pipeline(&self) -> Result<Vec<Value>, Thrown> {
        let mut pipeline = self.get_pipeline_without_filters()?;
        if self.stage_class(0)? == IndexStatsState::CLASS {
            return Ok(pipeline);
        }
        if let Some(Value::Array(first)) = pipeline.first_mut() {
            if let Some(Value::Array(geo_near)) = first.get_mut(&Key::from("$geoNear")) {
                let query = self.apply_filters(&util::get(geo_near, "query"))?;
                geo_near.insert("query", query);
                return Ok(pipeline);
            }
            if util::isset(first, "$match") {
                let query = self.apply_filters(&util::get(first, "$match"))?;
                first.insert("$match", query);
                return Ok(pipeline);
            }
        }
        let expression = self.apply_filters(&Value::Array(PhpArray::new()))?;
        if matches!(expression, Value::Array(_)) {
            pipeline.insert(0, Value::Array(php_array! { "$match" => expression }));
        }
        Ok(pipeline)
    }

    /// `getPipeline(false)`: the stages as they are, for a pipeline inside
    /// another one.
    ///
    /// # Errors
    ///
    /// What a method that built a stage threw.
    pub fn get_pipeline_without_filters(&self) -> Result<Vec<Value>, Thrown> {
        let stages = {
            let state = self.state();
            if let Some(error) = &state.error {
                return Err(error.clone());
            }
            state.stages.clone()
        };
        let mut pipeline = Vec::new();
        for stage in &stages {
            pipeline.extend(stage.expression(self)?);
        }
        Ok(pipeline)
    }

    /// `getStage($index)`, as a PHP value.
    ///
    /// # Errors
    ///
    /// `OutOfRangeException` when there is no such stage.
    pub fn get_stage(&self, index: usize) -> Result<Value, Thrown> {
        Ok(match self.entry(index)? {
            Entry::Stage(stage) => stage_value(stage, self),
            Entry::Object(object) => Value::Object(object),
        })
    }

    fn entry(&self, index: usize) -> Result<Entry, Thrown> {
        self.state().stages.get(index).cloned().ok_or_else(|| {
            Thrown::new(
                "OutOfRangeException",
                format!("Could not find stage with index {index}."),
                0,
            )
        })
    }

    fn stage_class(&self, index: usize) -> Result<String, Thrown> {
        Ok(match self.entry(index)? {
            Entry::Stage(stage) => stage.class().to_owned(),
            Entry::Object(object) => object.class().to_owned(),
        })
    }

    /// `graphLookup($from)`: adds a `$graphLookup` stage.
    pub fn graph_lookup(&self, from: &str) -> GraphLookup {
        self.add(GraphLookupState::new(self)).from(from)
    }

    /// `group()`: adds a `$group` stage.
    pub fn group(&self) -> Group {
        self.add(GroupState::new(self))
    }

    /// `hydrate($className)`: the class of the results; `None` gives
    /// arrays.
    pub fn hydrate(&self, class_name: Option<&str>) -> &Self {
        self.state().hydration_class = class_name.map(str::to_owned);
        self
    }

    /// `indexStats()`: adds a `$indexStats` stage.
    pub fn index_stats(&self) -> IndexStats {
        self.add(IndexStatsState)
    }

    /// `limit($limit)`: adds a `$limit` stage.
    pub fn limit(&self, limit: i64) -> Limit {
        self.add(LimitState::new(limit))
    }

    /// `lookup($from)`: adds a `$lookup` stage.
    pub fn lookup(&self, from: &str) -> Lookup {
        self.add(LookupState::new()).from(from)
    }

    /// `match()`: adds a `$match` stage.
    pub fn r#match(&self) -> MatchStage {
        self.add(MatchState::new(self))
    }

    /// `matchExpr()`: a query expression for a `$match` stage.
    pub fn match_expr(&self) -> query::Expr {
        let mut expr = query::Expr::new(self.0.dm.clone());
        expr.set_class_metadata(self.0.class.clone());
        expr
    }

    /// `merge()`: adds a `$merge` stage.
    pub fn merge(&self) -> Merge {
        self.add(MergeState::new())
    }

    /// `out($from)`: adds an `$out` stage.
    pub fn out(&self, from: impl Into<Value>) -> Out {
        self.add(OutState::new()).to(from)
    }

    /// `project()`: adds a `$project` stage.
    pub fn project(&self) -> Project {
        self.add(ProjectState::new(self))
    }

    /// `redact()`: adds a `$redact` stage.
    pub fn redact(&self) -> Redact {
        self.add(RedactState::new(self))
    }

    /// `replaceRoot($expression)`: adds a `$replaceRoot` stage. With
    /// `Value::Null`, the operators of the stage build the document.
    pub fn replace_root(&self, expression: impl Into<Value>) -> ReplaceRoot {
        self.add(ReplaceRootState::new(self, expression))
    }

    /// `replaceWith($expression)`: adds a `$replaceWith` stage, as
    /// [`Self::replace_root`].
    pub fn replace_with(&self, expression: impl Into<Value>) -> ReplaceWith {
        self.add(ReplaceWithState::new(self, expression))
    }

    /// `rewindable($rewindable)`: whether the result can be read again.
    pub fn rewindable(&self, rewindable: bool) -> &Self {
        self.state().rewindable = rewindable;
        self
    }

    /// `sample($size)`: adds a `$sample` stage.
    pub fn sample(&self, size: i64) -> Sample {
        self.add(SampleState::new(size))
    }

    /// `search()`: adds a `$search` stage.
    pub fn search(&self) -> Search {
        self.add(SearchState::default())
    }

    /// `set()`: adds a `$set` stage.
    pub fn set(&self) -> Set {
        self.add(SetState::new(self))
    }

    /// `setWindowFields()`: adds a `$setWindowFields` stage.
    pub fn set_window_fields(&self) -> SetWindowFields {
        self.add(SetWindowFieldsState::new(self))
    }

    /// `skip($skip)`: adds a `$skip` stage.
    pub fn skip(&self, skip: i64) -> Skip {
        self.add(SkipState::new(skip))
    }

    /// `sort($fieldName, $order)`: adds a `$sort` stage. `field_name` can be
    /// an array of names and orders; then `order` is `Value::Null`.
    pub fn sort(&self, field_name: impl Into<Value>, order: impl Into<Value>) -> Sort {
        let field_name = field_name.into();
        let order = order.into();
        self.add(SortState::new()).fields(|builder| {
            let fields = match field_name {
                Value::Array(fields) => fields,
                name => PhpArray::from_iter([(iterator::key_of(&name)?, order)]),
            };
            builder.persister()?.prepare_sort(&fields)
        })
    }

    /// `sortByCount($expression)`: adds a `$sortByCount` stage.
    pub fn sort_by_count(&self, expression: &str) -> SortByCount {
        self.add(SortByCountState::new(expression))
    }

    /// `vectorSearch()`: adds a `$vectorSearch` stage.
    pub fn vector_search(&self) -> VectorSearch {
        self.add(VectorSearchState::default())
    }

    /// `unionWith($collection)`: adds a `$unionWith` stage.
    pub fn union_with(&self, collection: &str) -> UnionWith {
        self.add(UnionWithState::new(self, collection))
    }

    /// `unset(...$fields)`: adds an `$unset` stage.
    pub fn unset(&self, fields: impl IntoIterator<Item = impl Into<String>>) -> UnsetStage {
        self.add(UnsetState::new(fields))
    }

    /// `unwind($fieldName)`: adds an `$unwind` stage.
    pub fn unwind(&self, field_name: &str) -> Unwind {
        self.add(UnwindState::new())
            .field_name(|builder| builder.persister()?.prepare_field_name(field_name))
    }

    /// `applyFilters($query)`: with the discriminator and the criteria of
    /// the enabled filters; an empty query is an object.
    fn apply_filters(&self, query: &Value) -> Result<Value, Thrown> {
        let persister = self.persister()?;
        let query = persister.add_discriminator_to_prepared_query(object::to_array(query));
        let query = persister.add_filter_to_prepared_query(query)?;
        Ok(if query.is_empty() {
            StdClass::object(query)
        } else {
            Value::Array(query)
        })
    }

    /// Calls the PHP method `method`; `None` for an unknown name.
    pub(super) fn call(&self, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "addFields" => self.add_fields(),
            "addStage" => {
                let stage = a.value(0);
                self.add_stage(stage.clone());
                self.state().error.take().map_or_else(|| Ok(stage), Err)
            },
            "bucket" => self.bucket(),
            "bucketAuto" => self.bucket_auto(),
            "collStats" => self.coll_stats(),
            "count" => self.count(&a.string(0)),
            "densify" => self.densify(&a.string(0)),
            "execute" => execute_is_deprecated()
                .and_then(|()| self.get_aggregation(a.array(0)))
                .and_then(|aggregation| aggregation.execute_value()),
            "expr" => Value::from(self.expr()),
            "facet" => self.facet(),
            "fill" => self.fill(),
            "geoNear" => self.geo_near(a.value(0), a.value(1)),
            "getAggregation" => self.get_aggregation(a.array(0)).map(Value::from),
            "getPipeline" => self.pipeline_answer(&a),
            "getStage" => self.get_stage(usize::try_from(a.int(0)).unwrap_or(usize::MAX)),
            "graphLookup" => self.graph_lookup(&a.string(0)),
            "group" => self.group(),
            "hydrate" => Value::from(self.hydrate(a.optional_string(0).as_deref())),
            "indexStats" => self.index_stats(),
            "limit" => self.limit(a.int(0)),
            "lookup" => self.lookup(&a.string(0)),
            "match" => self.r#match(),
            "matchExpr" => Value::from(self.match_expr()),
            "merge" => self.merge(),
            "out" => self.out(a.value(0)),
            "project" => self.project(),
            "redact" => self.redact(),
            "replaceRoot" => self.replace_root(a.value(0)),
            "replaceWith" => self.replace_with(a.value(0)),
            "rewindable" => Value::from(self.rewindable(a.bool(0, true))),
            "sample" => self.sample(a.int(0)),
            "search" => self.search(),
            "set" => self.set(),
            "setWindowFields" => self.set_window_fields(),
            "skip" => self.skip(a.int(0)),
            "sort" => self.sort(a.value(0), a.value(1)),
            "sortByCount" => self.sort_by_count(&a.string(0)),
            "vectorSearch" => self.vector_search(),
            "unionWith" => self.union_with(&a.string(0)),
            "unset" => self.unset(a.strings(0)),
            "unwind" => self.unwind(&a.string(0)),
        })
    }

    fn pipeline_answer(&self, arguments: &Arguments<'_>) -> Result<Value, Thrown> {
        let pipeline = match arguments.0.first() {
            None | Some(Value::Bool(true)) => self.get_pipeline()?,
            Some(Value::Bool(false)) => self.get_pipeline_without_filters()?,
            Some(other) => {
                return Err(Thrown::new(
                    "TypeError",
                    format!(
                        "Argument 1 passed to {CLASS}::getPipeline must be of the type bool, {} given",
                        util::gettype(other)
                    ),
                    0,
                ));
            }
        };
        PhpArray::list(pipeline).into_answer()
    }
}

impl PhpObject for BuilderObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Answer {
        Builder(self.this.upgrade()?).call(name, arguments)
    }
}

impl From<Builder> for Value {
    fn from(builder: Builder) -> Self {
        Self::Object(builder.0)
    }
}

impl From<&Builder> for Value {
    fn from(builder: &Builder) -> Self {
        builder.clone().into()
    }
}

fn execute_is_deprecated() -> Result<(), Thrown> {
    deprecation::trigger(
        "2.2",
        "Using \"Doctrine\\ODM\\MongoDB\\Aggregation\\Builder::execute\" is deprecated. Please use \"Doctrine\\ODM\\MongoDB\\Aggregation\\Builder::getAggregation()\" instead.",
    )
}

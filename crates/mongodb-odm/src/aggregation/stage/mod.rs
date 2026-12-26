//! `Doctrine\ODM\MongoDB\Aggregation\Stage`: the stages of a pipeline.
//!
//! [`Stage<S>`] is the handle of a stage whose data is `S`, for example
//! [`Limit`] with [`LimitState`]. It dereferences to its [`Builder`]: the
//! methods that every PHP stage passes on to its builder are the methods of
//! the builder itself. A stage of your own is an `S` that implements
//! [`StageState`]; [`Builder::add`] adds it.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::any::Any;
use std::fmt;
use std::ops::Deref;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};

use super::builder::Builder;
use super::expr::Expr;
use super::operators::{AccumulatorOperators, ExpressionOperators, Operate, WindowOperators};
use crate::arguments::{Answer, Arguments, IntoAnswer};
use crate::poison::IgnorePoison;
use crate::{iterator, mongodb_exception};

mod bucket;
mod fill;
mod geo_near;
mod graph_lookup;
mod lookup;
mod match_stage;
mod merge;
mod operator_stages;
pub mod search;
mod set_window_fields;
mod simple;
mod union_with;
mod vector_search;

pub use bucket::{
    Bucket, BucketAuto, BucketAutoOutput, BucketAutoState, BucketOutput, BucketOutputState,
    BucketState,
};
pub use fill::{Fill, FillOutput, FillOutputState, FillState};
pub use geo_near::{GeoNear, GeoNearState};
pub use graph_lookup::{GraphLookup, GraphLookupMatch, GraphLookupMatchState, GraphLookupState};
pub use lookup::{Lookup, LookupState};
pub use match_stage::{MatchStage, MatchState};
pub use merge::{Merge, MergeState};
pub use operator_stages::{
    AddFields, AddFieldsState, Group, GroupState, Project, ProjectState, Redact, RedactState,
    ReplaceRoot, ReplaceRootState, ReplaceWith, ReplaceWithState, Set, SetState,
};
pub use search::{Search, SearchState};
pub use set_window_fields::{
    SetWindowFields, SetWindowFieldsState, WindowOutput, WindowOutputState,
};
pub use simple::{
    CollStats, CollStatsState, Count, CountState, Densify, DensifyState, Facet, FacetState,
    IndexStats, IndexStatsState, Limit, LimitState, Out, OutState, Sample, SampleState, Skip,
    SkipState, Sort, SortByCount, SortByCountState, SortState, UnsetStage, UnsetState, Unwind,
    UnwindState,
};
pub use union_with::{UnionWith, UnionWithState};
pub use vector_search::{VectorSearch, VectorSearchState};

/// The data of a stage and what makes it a stage.
pub trait StageState: Send + Sized + 'static {
    /// The PHP class.
    const CLASS: &'static str;

    /// `getExpression()`: the stage of the pipeline; `None` leaves the stage
    /// out.
    ///
    /// # Errors
    ///
    /// What the conversion of the names and values throws.
    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown>;

    /// Calls a method of the PHP class by its name; `None` when the class
    /// does not have it.
    fn call(
        stage: &Stage<Self>,
        method: &str,
        arguments: &[Value],
    ) -> Option<Result<Value, Thrown>> {
        let _ = (stage, method, arguments);
        None
    }
}

/// A stage whose operators build an expression.
pub trait WithExpr: StageState {
    /// The expression.
    fn expr(&self) -> &Expr;
}

/// The data of a stage, shared by its handles and its builder.
pub(super) struct Shared<S> {
    state: Mutex<S>,
    error: Mutex<Option<Thrown>>,
    /// The PHP object, while a handle of it exists.
    object: Mutex<Weak<StageObject>>,
}

/// [`Shared`] without the type of its data.
pub(super) trait AnyStage: Send + Sync {
    fn class(&self) -> &'static str;
    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown>;
    fn object(self: Arc<Self>, builder: &Builder) -> Arc<StageObject>;
    fn call(self: Arc<Self>, object: Arc<StageObject>, method: &str, arguments: &[Value])
    -> Answer;
    fn any(self: Arc<Self>) -> Arc<dyn Any + Send + Sync>;
}

impl<S: StageState> Shared<S> {
    fn new(state: S) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(state),
            error: Mutex::default(),
            object: Mutex::default(),
        })
    }

    fn state(&self) -> MutexGuard<'_, S> {
        self.state.lock().ignore_poison()
    }

    fn handle(self: Arc<Self>, builder: &Builder, parent: Option<Arc<StageObject>>) -> Stage<S> {
        let mut known = self.object.lock().ignore_poison();
        let object = known.upgrade().unwrap_or_else(|| {
            let object = Arc::new_cyclic(|this| StageObject {
                builder: builder.clone(),
                parent,
                shared: self.clone(),
                this: this.clone(),
            });
            *known = Arc::downgrade(&object);
            object
        });
        drop(known);
        Stage {
            object,
            shared: self,
        }
    }
}

impl<S: StageState> AnyStage for Shared<S> {
    fn class(&self) -> &'static str {
        S::CLASS
    }

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        if let Some(error) = &*self.error.lock().ignore_poison() {
            return Err(error.clone());
        }
        self.state().expression(builder)
    }

    fn object(self: Arc<Self>, builder: &Builder) -> Arc<StageObject> {
        self.handle(builder, None).object
    }

    fn call(
        self: Arc<Self>,
        object: Arc<StageObject>,
        method: &str,
        arguments: &[Value],
    ) -> Answer {
        S::call(
            &Stage {
                object,
                shared: self,
            },
            method,
            arguments,
        )
    }

    fn any(self: Arc<Self>) -> Arc<dyn Any + Send + Sync> {
        self
    }
}

/// The PHP object of a stage.
pub(super) struct StageObject {
    builder: Builder,
    /// The stage this one is a part of: `$setWindowFields` of its output,
    /// `$search` of its operator.
    parent: Option<Arc<Self>>,
    shared: Arc<dyn AnyStage>,
    this: Weak<Self>,
}

impl fmt::Debug for StageObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stage")
            .field("class", &self.shared.class())
            .field("expression", &self.shared.expression(&self.builder))
            .finish_non_exhaustive()
    }
}

/// A stage of an aggregation pipeline, with the data `S`.
pub struct Stage<S> {
    object: Arc<StageObject>,
    shared: Arc<Shared<S>>,
}

impl<S> Clone for Stage<S> {
    fn clone(&self) -> Self {
        Self {
            object: self.object.clone(),
            shared: self.shared.clone(),
        }
    }
}

impl<S> fmt::Debug for Stage<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.object.fmt(f)
    }
}

impl<S> Deref for Stage<S> {
    type Target = Builder;

    fn deref(&self) -> &Builder {
        &self.object.builder
    }
}

impl<S: StageState> Stage<S> {
    /// A stage that is not in the pipeline of its builder, as PHP's
    /// `new Limit($builder, 10)`.
    pub fn new(builder: &Builder, state: S) -> Self {
        Shared::new(state).handle(builder, None)
    }

    /// `getExpression()`.
    ///
    /// # Errors
    ///
    /// What a method that built the stage threw, or what the conversion of
    /// the names and values throws.
    pub fn get_expression(&self) -> Result<Option<PhpArray>, Thrown> {
        self.shared.expression(&self.object.builder)
    }

    /// `rewindable($rewindable)`: of the builder.
    #[must_use]
    pub fn rewindable(&self, rewindable: bool) -> Self {
        self.object.builder.rewindable(rewindable);
        self.clone()
    }

    pub(super) fn shared(&self) -> Arc<dyn AnyStage> {
        self.shared.clone()
    }

    /// The builder that holds the stage.
    pub(super) fn builder(&self) -> &Builder {
        &self.object.builder
    }

    pub(super) fn state(&self) -> MutexGuard<'_, S> {
        self.shared.state()
    }

    /// Changes the data of the stage.
    fn update(&self, change: impl FnOnce(&mut S)) -> Self {
        change(&mut self.state());
        self.clone()
    }

    /// Changes the data of the stage, and keeps the first error.
    fn try_update(&self, change: impl FnOnce(&mut S, &Builder) -> Result<(), Thrown>) -> Self {
        let result = change(&mut self.state(), &self.object.builder);
        if let Err(error) = result {
            self.shared
                .error
                .lock()
                .ignore_poison()
                .get_or_insert(error);
        }
        self.clone()
    }

    /// A stage that is a part of this one.
    fn part<P: StageState>(&self, part: &Arc<Shared<P>>) -> Stage<P> {
        part.clone()
            .handle(&self.object.builder, Some(self.object.clone()))
    }

    /// The stage that this one is a part of.
    fn parent<P: StageState>(&self) -> Stage<P> {
        self.object
            .parent
            .as_ref()
            .and_then(|parent| parent.stage::<P>())
            .unwrap_or_else(|| unreachable!("a part of a stage is made by that stage"))
    }

    fn take_error(&self) -> Option<Thrown> {
        self.shared.error.lock().ignore_poison().take()
    }
}

impl StageObject {
    /// The handle, when the data of the stage is `S`.
    fn stage<S: StageState>(&self) -> Option<Stage<S>> {
        Some(Stage {
            object: self.this.upgrade()?,
            shared: self.shared.clone().any().downcast::<Shared<S>>().ok()?,
        })
    }
}

/// `$value instanceof Stage`: the builder of the stage.
pub(super) fn builder_of_stage(value: &Value) -> Option<Builder> {
    value
        .as_object()?
        .downcast_ref::<StageObject>()
        .map(|stage| stage.builder.clone())
}

/// The data of a stage of any type.
pub(super) fn shared_of(value: &Value) -> Option<Arc<dyn AnyStage>> {
    value
        .as_object()?
        .downcast_ref::<StageObject>()
        .map(|stage| stage.shared.clone())
}

impl PhpObject for StageObject {
    fn class(&self) -> &str {
        self.shared.class()
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        self.shared.class().eq_ignore_ascii_case(class)
            || class.eq_ignore_ascii_case("Doctrine\\ODM\\MongoDB\\Aggregation\\Stage")
            || search::is_instance(self, class)
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Answer {
        let object = self.this.upgrade()?;
        if let Some(answer) = self.shared.clone().call(object.clone(), name, arguments) {
            return Some(answer);
        }
        if name.eq_ignore_ascii_case("getExpression") {
            return Some(
                self.shared
                    .expression(&self.builder)
                    .map(|expression| expression.map_or(Value::Null, Value::Array)),
            );
        }
        if name.eq_ignore_ascii_case("rewindable") {
            self.builder.rewindable(Arguments(arguments).bool(0, true));
            return Some(Ok(Value::Object(object)));
        }
        self.builder.call(name, arguments)
    }
}

impl<S> From<Stage<S>> for Value {
    fn from(stage: Stage<S>) -> Self {
        Self::Object(stage.object)
    }
}

impl<S> From<&Stage<S>> for Value {
    fn from(stage: &Stage<S>) -> Self {
        stage.clone().into()
    }
}

impl<S: StageState> IntoAnswer for Stage<S> {
    fn into_answer(self) -> Result<Value, Thrown> {
        self.take_error().map_or_else(|| Ok(self.into()), Err)
    }
}

impl<S: WithExpr> Operate for Stage<S> {
    fn operate(&self, method: &str, arguments: Vec<Value>) -> Self {
        let expr = self.state().expr().clone();
        drop(expr.operate(method, arguments));
        self.clone()
    }
}

impl<S: WithExpr> AccumulatorOperators for Stage<S> {}
impl<S: WithExpr> WindowOperators for Stage<S> {}
impl<S: WithExpr> ExpressionOperators for Stage<S> {}

/// [`StageState::call`] of a stage whose methods are those of its
/// expression.
fn call_expr<S: WithExpr>(stage: &Stage<S>, method: &str, arguments: &[Value]) -> Answer {
    let expr = stage.state().expr().clone();
    let result = expr.apply(method, arguments)?;
    Some(result.map(|()| stage.into()))
}

/// A pipeline that a stage holds: a builder, or what the caller gave.
#[derive(Debug, Clone)]
enum Pipeline {
    Builder(Builder),
    Value(Value),
}

impl Pipeline {
    /// `$pipeline instanceof Stage ? $pipeline->builder : $pipeline`; the
    /// builder of the stage itself is an error.
    fn new(pipeline: Value, owner: &Builder, usage: &str) -> Result<Self, Thrown> {
        let Some(builder) = Builder::of(&pipeline).or_else(|| builder_of_stage(&pipeline)) else {
            return Ok(Self::Value(pipeline));
        };
        if builder.same(owner) {
            return Err(mongodb_exception::invalid_argument(format!(
                "Cannot use the same Builder instance for {usage} pipeline."
            )));
        }
        Ok(Self::Builder(builder))
    }

    fn value(&self) -> Result<Value, Thrown> {
        match self {
            Self::Builder(builder) => builder
                .get_pipeline_without_filters()
                .map(|pipeline| Value::Array(PhpArray::list(pipeline))),
            Self::Value(value) => Ok(value.clone()),
        }
    }
}

/// `[$name => $value]`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the type of `StageState::get_expression()`"
)]
fn stage(name: &str, value: impl Into<Value>) -> Result<Option<PhpArray>, Thrown> {
    let mut array = PhpArray::new();
    array.insert(Key::from(name), value.into());
    Ok(Some(array))
}

/// `$fields = is_array($fieldName) ? $fieldName : [$fieldName => $order]`,
/// with `'asc'` as `1`, another string as `-1` and the names in `meta` as
/// `{$meta: name}`.
fn sort_fields(field_name: &Value, order: Value, meta: &[&str]) -> Result<PhpArray, Thrown> {
    let fields = match field_name {
        Value::Array(fields) => fields.clone(),
        name => PhpArray::from_iter([(iterator::key_of(name)?, order)]),
    };
    let mut sort = PhpArray::new();
    for (field, order) in fields.iter() {
        let order = match order {
            Value::String(order) if meta.iter().any(|m| m.as_bytes() == order.as_bytes()) => {
                let mut array = PhpArray::new();
                array.insert("$meta", order.clone().into());
                Value::Array(array)
            }
            Value::String(order) if order.as_bytes().eq_ignore_ascii_case(b"asc") => Value::Int(1),
            Value::String(_) => Value::Int(-1),
            order => order.clone(),
        };
        sort.insert(field.clone(), order);
    }
    Ok(sort)
}

/// The object of a stage as a PHP value.
pub(super) fn stage_value(shared: Arc<dyn AnyStage>, builder: &Builder) -> Value {
    let object: Object = shared.object(builder);
    Value::Object(object)
}

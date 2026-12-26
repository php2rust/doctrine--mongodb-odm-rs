//! The stages that have only a few settings.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/CollStats.php src/Aggregation/Stage/Count.php src/Aggregation/Stage/Densify.php src/Aggregation/Stage/Facet.php src/Aggregation/Stage/IndexStats.php src/Aggregation/Stage/Limit.php src/Aggregation/Stage/Out.php src/Aggregation/Stage/Sample.php src/Aggregation/Stage/Skip.php src/Aggregation/Stage/Sort.php src/Aggregation/Stage/SortByCount.php src/Aggregation/Stage/UnsetStage.php src/Aggregation/Stage/Unwind.php

#![expect(clippy::disallowed_types, reason = "the metadata of a class is shared")]

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};

use super::{Builder, Stage, StageState, builder_of_stage, sort_fields, stage};
use crate::arguments::{Answer, Arguments, answers};
use crate::mapping::class_metadata::ClassMetadata;
use crate::mapping::mapping_exception;
use crate::{mongodb_exception, util};

/// A `$collStats` stage.
pub type CollStats = Stage<CollStatsState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\CollStats`.
#[derive(Debug, Default)]
pub struct CollStatsState {
    /// `latencyStats`, and whether with histograms.
    latency_stats: Option<bool>,
    storage_stats: bool,
}

impl StageState for CollStatsState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\CollStats";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut stats = PhpArray::new();
        if let Some(histograms) = self.latency_stats {
            stats.insert(
                "latencyStats",
                php_array! { "histograms" => histograms }.into(),
            );
        }
        if self.storage_stats {
            stats.insert("storageStats", PhpArray::new().into());
        }
        stage("$collStats", stats)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "showLatencyStats" => stage.show_latency_stats(a.bool(0, false)),
            "showStorageStats" => stage.show_storage_stats(),
        })
    }
}

impl Stage<CollStatsState> {
    /// `showLatencyStats($histograms)`: adds the latency statistics.
    #[must_use]
    pub fn show_latency_stats(&self, histograms: bool) -> Self {
        self.update(|state| state.latency_stats = Some(histograms))
    }

    /// `showStorageStats()`: adds the storage statistics.
    #[must_use]
    pub fn show_storage_stats(&self) -> Self {
        self.update(|state| state.storage_stats = true)
    }
}

/// A `$count` stage.
pub type Count = Stage<CountState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Count`.
#[derive(Debug)]
pub struct CountState(String);

impl CountState {
    /// `new Count($builder, $fieldName)`.
    pub fn new(field_name: &str) -> Self {
        Self(field_name.to_owned())
    }
}

impl StageState for CountState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Count";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage("$count", self.0.as_str())
    }
}

/// A `$densify` stage.
pub type Densify = Stage<DensifyState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Densify`.
#[derive(Debug)]
pub struct DensifyState {
    field: String,
    partition_by_fields: Vec<String>,
    range: PhpArray,
}

impl DensifyState {
    /// `new Densify($builder, $fieldName)`.
    pub fn new(field_name: &str) -> Self {
        Self {
            field: field_name.to_owned(),
            partition_by_fields: Vec::new(),
            range: PhpArray::new(),
        }
    }
}

impl StageState for DensifyState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Densify";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut params = php_array! {
            "field" => self.field.as_str(),
            "range" => StdClass::object(self.range.clone()),
        };
        if !self.partition_by_fields.is_empty() {
            params.insert(
                "partitionByFields",
                PhpArray::list(self.partition_by_fields.iter().map(|f| f.as_str().into())).into(),
            );
        }
        stage("$densify", StdClass::object(params))
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "partitionByFields" => stage.partition_by_fields(a.strings(0)),
            "range" => stage.range(a.value(0), a.value(1), &a.string(2)),
        })
    }
}

impl Stage<DensifyState> {
    /// `partitionByFields(...$fields)`: the fields that make the groups.
    #[must_use]
    pub fn partition_by_fields(&self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.update(|state| {
            state.partition_by_fields = fields.into_iter().map(Into::into).collect();
        })
    }

    /// `range($bounds, $step, $unit)`: `bounds` is `full`, `partition` or an
    /// array of two values; `unit` is empty for numbers.
    #[must_use]
    pub fn range(&self, bounds: impl Into<Value>, step: impl Into<Value>, unit: &str) -> Self {
        self.update(|state| {
            state.range = php_array! { "bounds" => bounds.into(), "step" => step.into() };
            if !unit.is_empty() {
                state.range.insert("unit", unit.into());
            }
        })
    }
}

/// A `$facet` stage.
pub type Facet = Stage<FacetState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Facet`.
#[derive(Debug, Default)]
pub struct FacetState {
    pipelines: Vec<(String, Builder)>,
    field: Option<String>,
}

impl StageState for FacetState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Facet";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut pipelines = PhpArray::new();
        for (field, builder) in &self.pipelines {
            pipelines.insert(
                field.as_str(),
                PhpArray::list(builder.get_pipeline_without_filters()?).into(),
            );
        }
        stage("$facet", pipelines)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "field" => stage.field(&a.string(0)),
            "pipeline" => stage.pipeline(a.value(0)),
        })
    }
}

impl Stage<FacetState> {
    /// `field($field)`: the field for the next pipeline.
    #[must_use]
    pub fn field(&self, field: &str) -> Self {
        self.update(|state| state.field = Some(field.to_owned()))
    }

    /// `pipeline($builder)`: the pipeline of the field, a builder or a stage
    /// of a builder.
    #[must_use]
    pub fn pipeline(&self, builder: impl Into<Value>) -> Self {
        let value = builder.into();
        self.try_update(|state, _| {
            let method = format!("{}::pipeline", FacetState::CLASS);
            let Some(field) = &state.field else {
                return Err(mongodb_exception::logic(format!(
                    "{method} requires setting a current field using field()."
                )));
            };
            let Some(builder) = Builder::of(&value).or_else(|| builder_of_stage(&value)) else {
                return Err(mongodb_exception::invalid_argument(format!(
                    "{method} expects either an aggregation builder or an aggregation stage."
                )));
            };
            match state.pipelines.iter_mut().find(|(known, _)| known == field) {
                Some((_, known)) => *known = builder,
                None => state.pipelines.push((field.clone(), builder)),
            }
            Ok(())
        })
    }
}

/// An `$indexStats` stage.
pub type IndexStats = Stage<IndexStatsState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\IndexStats`.
#[derive(Debug, Default)]
pub struct IndexStatsState;

impl StageState for IndexStatsState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\IndexStats";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage("$indexStats", StdClass::object(PhpArray::new()))
    }
}

/// A `$limit` stage.
pub type Limit = Stage<LimitState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Limit`.
#[derive(Debug)]
pub struct LimitState(i64);

impl LimitState {
    /// `new Limit($builder, $limit)`.
    pub const fn new(limit: i64) -> Self {
        Self(limit)
    }
}

impl StageState for LimitState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Limit";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage("$limit", self.0)
    }
}

/// An `$out` stage.
pub type Out = Stage<OutState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Out`.
#[derive(Debug, Default)]
pub struct OutState(Value);

impl OutState {
    /// The state before [`Stage::to`].
    pub fn new() -> Self {
        Self::default()
    }
}

impl StageState for OutState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Out";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage("$out", self.0.clone())
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "out" => stage.to(a.value(0)),
        })
    }
}

impl Stage<OutState> {
    /// `out($collection)` of the stage: a document class, the name of a
    /// collection or an array for the server.
    #[must_use]
    pub fn to(&self, collection: impl Into<Value>) -> Self {
        let collection = collection.into();
        self.try_update(|state, builder| {
            state.0 = match collection_class(builder, &collection)? {
                Some(class) if class.read().is_sharded() => {
                    return Err(
                        mapping_exception::cannot_use_sharded_collection_in_out_stage(class.name()),
                    );
                }
                Some(class) => class.get_collection().into(),
                None => collection,
            };
            Ok(())
        })
    }
}

/// The metadata of the document class that a collection argument names;
/// `None` for another name or an array.
pub(super) fn collection_class(
    builder: &Builder,
    collection: &Value,
) -> Result<Option<Arc<ClassMetadata>>, Thrown> {
    let Value::String(name) = collection else {
        return Ok(None);
    };
    match builder.dm().get_class_metadata(&name.to_string_lossy()) {
        Ok(class) => Ok(Some(class)),
        Err(error) if mapping_exception::is_mapping_exception(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// A `$sample` stage.
pub type Sample = Stage<SampleState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Sample`.
#[derive(Debug)]
pub struct SampleState(i64);

impl SampleState {
    /// `new Sample($builder, $size)`.
    pub const fn new(size: i64) -> Self {
        Self(size)
    }
}

impl StageState for SampleState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Sample";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage("$sample", php_array! { "size" => self.0 })
    }
}

/// A `$skip` stage.
pub type Skip = Stage<SkipState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Skip`.
#[derive(Debug)]
pub struct SkipState(i64);

impl SkipState {
    /// `new Skip($builder, $skip)`.
    pub const fn new(skip: i64) -> Self {
        Self(skip)
    }
}

impl StageState for SkipState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Skip";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage("$skip", self.0)
    }
}

/// A `$sort` stage.
pub type Sort = Stage<SortState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Sort`.
#[derive(Debug, Default)]
pub struct SortState(PhpArray);

impl SortState {
    /// The state before [`Stage::fields`].
    pub fn new() -> Self {
        Self::default()
    }
}

impl StageState for SortState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Sort";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage("$sort", self.0.clone())
    }
}

impl Stage<SortState> {
    /// The constructor's `$fieldName` as an array: the fields and their
    /// orders, names in the database.
    #[must_use]
    pub fn fields(&self, fields: impl FnOnce(&Builder) -> Result<PhpArray, Thrown>) -> Self {
        self.try_update(|state, builder| {
            let fields = Value::Array(fields(builder)?);
            state.0 = sort_fields(&fields, Value::Null, &["textScore"])?;
            Ok(())
        })
    }
}

/// A `$sortByCount` stage.
pub type SortByCount = Stage<SortByCountState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\SortByCount`.
#[derive(Debug)]
pub struct SortByCountState(String);

impl SortByCountState {
    /// `new SortByCount($builder, $fieldName, $dm, $class)`.
    pub fn new(field_name: &str) -> Self {
        Self(field_name.to_owned())
    }
}

impl StageState for SortByCountState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\SortByCount";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        // `substr($fieldName, 1)`: the name after the `$`.
        let name: String = self.0.chars().skip(1).collect();
        let name = builder.persister()?.prepare_field_name(&name)?;
        stage("$sortByCount", format!("${name}"))
    }
}

/// An `$unset` stage.
pub type UnsetStage = Stage<UnsetState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\UnsetStage`.
#[derive(Debug)]
pub struct UnsetState(Vec<String>);

impl UnsetState {
    /// `new UnsetStage($builder, $documentPersister, ...$fields)`.
    pub fn new(fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self(fields.into_iter().map(Into::into).collect())
    }
}

impl StageState for UnsetState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\UnsetStage";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let persister = builder.persister()?;
        let mut fields = PhpArray::new();
        for field in &self.0 {
            util::push(&mut fields, persister.prepare_field_name(field)?)?;
        }
        stage("$unset", fields)
    }
}

/// An `$unwind` stage.
pub type Unwind = Stage<UnwindState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Unwind`.
#[derive(Debug, Default)]
pub struct UnwindState {
    field_name: String,
    include_array_index: Option<String>,
    preserve_null_and_empty_arrays: bool,
}

impl UnwindState {
    /// The state before [`Stage::field_name`].
    pub fn new() -> Self {
        Self::default()
    }
}

impl StageState for UnwindState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Unwind";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        if self.include_array_index.is_none() && !self.preserve_null_and_empty_arrays {
            return stage("$unwind", self.field_name.as_str());
        }
        let mut unwind =
            PhpArray::from_iter([(Key::from("path"), Value::from(self.field_name.as_str()))]);
        if let Some(index) = self
            .include_array_index
            .as_deref()
            .filter(|i| !i.is_empty())
        {
            unwind.insert("includeArrayIndex", index.into());
        }
        if self.preserve_null_and_empty_arrays {
            unwind.insert("preserveNullAndEmptyArrays", true.into());
        }
        stage("$unwind", unwind)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "includeArrayIndex" => stage.include_array_index(&a.string(0)),
            "preserveNullAndEmptyArrays" => {
                stage.preserve_null_and_empty_arrays(a.bool(0, true))
            },
        })
    }
}

impl Stage<UnwindState> {
    /// The constructor's `$fieldName`.
    #[must_use]
    pub fn field_name(&self, field: impl FnOnce(&Builder) -> Result<String, Thrown>) -> Self {
        self.try_update(|state, builder| {
            state.field_name = field(builder)?;
            Ok(())
        })
    }

    /// `includeArrayIndex($includeArrayIndex)`: the field for the index of
    /// the element.
    #[must_use]
    pub fn include_array_index(&self, field: &str) -> Self {
        self.update(|state| state.include_array_index = Some(field.to_owned()))
    }

    /// `preserveNullAndEmptyArrays($preserveNullAndEmptyArrays)`: keeps the
    /// documents without an element.
    #[must_use]
    pub fn preserve_null_and_empty_arrays(&self, preserve: bool) -> Self {
        self.update(|state| state.preserve_null_and_empty_arrays = preserve)
    }
}

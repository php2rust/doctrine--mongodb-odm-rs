//! `$search`: MongoDB Atlas Search, and its operators.
//!
//! [`Operator<S, P>`] is the handle of a search operator with the data `S`.
//! `P` tells what it is a part of: [`Search`] (or an embedded document of
//! it), or [`Compound`]; an operator of a compound operator also has the
//! methods of the compound to add the next clause.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/Search.php src/Aggregation/Stage/Search/AbstractSearchOperator.php src/Aggregation/Stage/Search/Compound/CompoundedAutocomplete.php src/Aggregation/Stage/Search/Compound/CompoundedEmbeddedDocument.php src/Aggregation/Stage/Search/Compound/CompoundedEquals.php src/Aggregation/Stage/Search/Compound/CompoundedExists.php src/Aggregation/Stage/Search/Compound/CompoundedGeoShape.php src/Aggregation/Stage/Search/Compound/CompoundedGeoWithin.php src/Aggregation/Stage/Search/Compound/CompoundedMoreLikeThis.php src/Aggregation/Stage/Search/Compound/CompoundedNear.php src/Aggregation/Stage/Search/Compound/CompoundedPhrase.php src/Aggregation/Stage/Search/Compound/CompoundedQueryString.php src/Aggregation/Stage/Search/Compound/CompoundedRange.php src/Aggregation/Stage/Search/Compound/CompoundedRegex.php src/Aggregation/Stage/Search/Compound/CompoundedText.php src/Aggregation/Stage/Search/Compound/CompoundedWildcard.php src/Aggregation/Stage/Search/CompoundSearchOperatorInterface.php src/Aggregation/Stage/Search/CompoundedSearchOperatorTrait.php src/Aggregation/Stage/Search/ScoredSearchOperator.php src/Aggregation/Stage/Search/ScoredSearchOperatorTrait.php src/Aggregation/Stage/Search/SearchOperator.php src/Aggregation/Stage/Search/SupportsAllSearchOperators.php src/Aggregation/Stage/Search/SupportsAllSearchOperatorsTrait.php src/Aggregation/Stage/Search/SupportsAutocompleteOperator.php src/Aggregation/Stage/Search/SupportsCompoundOperator.php src/Aggregation/Stage/Search/SupportsCompoundableOperatorsTrait.php src/Aggregation/Stage/Search/SupportsCompoundableSearchOperators.php src/Aggregation/Stage/Search/SupportsEmbeddableSearchOperators.php src/Aggregation/Stage/Search/SupportsEmbeddedDocumentOperator.php src/Aggregation/Stage/Search/SupportsEqualsOperator.php src/Aggregation/Stage/Search/SupportsExistsOperator.php src/Aggregation/Stage/Search/SupportsGeoShapeOperator.php src/Aggregation/Stage/Search/SupportsGeoWithinOperator.php src/Aggregation/Stage/Search/SupportsMoreLikeThisOperator.php src/Aggregation/Stage/Search/SupportsNearOperator.php src/Aggregation/Stage/Search/SupportsPhraseOperator.php src/Aggregation/Stage/Search/SupportsQueryStringOperator.php src/Aggregation/Stage/Search/SupportsRangeOperator.php src/Aggregation/Stage/Search/SupportsRegexOperator.php src/Aggregation/Stage/Search/SupportsTextOperator.php src/Aggregation/Stage/Search/SupportsWildcardOperator.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::fmt;
use std::marker::PhantomData;
use std::ops::Deref;
use std::sync::Arc;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};

use super::{Builder, Stage, StageObject, StageState, sort_fields, stage};
use crate::arguments::{Answer, Arguments, IntoAnswer, IntoArguments, answers};
use crate::util;

mod compound;
mod operators;

pub use compound::{Compound, CompoundState, EmbeddedDocumentState};
pub use operators::{
    AutocompleteState, EqualsState, ExistsState, GeoShapeState, GeoWithinState, MoreLikeThisState,
    NearState, PhraseState, QueryStringState, RangeState, RegexState, TextState, WildcardState,
};

/// `autocomplete`.
pub type Autocomplete<P = Search> = Operator<AutocompleteState, P>;
/// `embeddedDocument`.
pub type EmbeddedDocument<P = Search> = Operator<EmbeddedDocumentState, P>;
/// `equals`.
pub type Equals<P = Search> = Operator<EqualsState, P>;
/// `exists`.
pub type Exists<P = Search> = Operator<ExistsState, P>;
/// `geoShape`.
pub type GeoShape<P = Search> = Operator<GeoShapeState, P>;
/// `geoWithin`.
pub type GeoWithin<P = Search> = Operator<GeoWithinState, P>;
/// `moreLikeThis`.
pub type MoreLikeThis<P = Search> = Operator<MoreLikeThisState, P>;
/// `near`.
pub type Near<P = Search> = Operator<NearState, P>;
/// `phrase`.
pub type Phrase<P = Search> = Operator<PhraseState, P>;
/// `queryString`.
pub type QueryString<P = Search> = Operator<QueryStringState, P>;
/// `range`.
pub type Range<P = Search> = Operator<RangeState, P>;
/// `regex`.
pub type Regex<P = Search> = Operator<RegexState, P>;
/// `text`.
pub type Text<P = Search> = Operator<TextState, P>;
/// `wildcard`.
pub type Wildcard<P = Search> = Operator<WildcardState, P>;

/// A `$search` stage.
pub type Search = Stage<SearchState>;

/// The data of a search operator.
pub trait OperatorState: Send + Sized + 'static {
    /// The PHP class.
    const CLASS: &'static str;

    /// `getOperatorName()`.
    const NAME: &'static str;

    /// `getOperatorParams()`.
    ///
    /// # Errors
    ///
    /// What the conversion of the names and values throws.
    fn params(&self, builder: &Builder) -> Result<PhpArray, Thrown>;

    /// Calls a method of the PHP class by its name.
    fn call<P: Parent>(
        operator: &Operator<Self, P>,
        method: &str,
        arguments: &[Value],
    ) -> Option<Result<Value, Thrown>>;
}

/// An operator with a score (`ScoredSearchOperator`).
pub trait Scored: OperatorState {}

/// What a search operator is a part of.
pub trait Parent: Clone + Send + 'static {
    /// Calls a method that the operator has because of this parent.
    #[doc(hidden)]
    fn call(&self, method: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>>;

    /// The parent of an operator with this PHP object.
    #[doc(hidden)]
    fn of(object: &OperatorObject) -> Option<Self>;
}

/// The PHP object of an operator.
#[derive(Clone)]
pub struct OperatorObject(Arc<StageObject>);

impl fmt::Debug for OperatorObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Parent for Search {
    fn call(&self, method: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        SearchState::call(self, method, arguments)
    }

    fn of(object: &OperatorObject) -> Option<Self> {
        object.0.parent.as_ref()?.stage()
    }
}

/// `$stage instanceof $class`, for the abstract classes and interfaces of
/// the search operators.
pub(super) fn is_instance(stage: &StageObject, class: &str) -> bool {
    let known = |name: &str| {
        class
            .strip_prefix("Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search\\")
            .is_some_and(|short| short.eq_ignore_ascii_case(name))
    };
    let compound = |object: &StageObject| object.shared.class() == CompoundState::CLASS;
    let is_operator = stage
        .shared
        .class()
        .starts_with("Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search\\");
    is_operator
        && (known("AbstractSearchOperator")
            || known("SearchOperator")
            || known("CompoundSearchOperatorInterface")
                && (compound(stage) || stage.parent.as_deref().is_some_and(compound)))
}

/// The data of an operator as the data of a stage: in PHP a search operator
/// is a stage too.
pub struct OperatorStage<S, P> {
    state: S,
    score: Option<PhpArray>,
    parent: PhantomData<fn() -> P>,
}

impl<S: OperatorState, P: Parent> OperatorStage<S, P> {
    fn params(&self, builder: &Builder) -> Result<Value, Thrown> {
        let mut params = self.state.params(builder)?;
        if let Some(score) = &self.score {
            params.insert("score", StdClass::object(score.clone()));
        }
        Ok(StdClass::object(params))
    }
}

impl<S: OperatorState, P: Parent> StageState for OperatorStage<S, P> {
    const CLASS: &'static str = S::CLASS;

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        stage(S::NAME, self.params(builder)?)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let operator = Operator(stage.clone());
        if let Some(answer) = S::call(&operator, method, arguments) {
            return Some(answer);
        }
        let known = answers!(method, {
            "getOperatorName" => Value::from(S::NAME),
            "getOperatorParams" => {
                let params = stage.state().params(stage.builder());
                params
            },
        });
        known.or_else(|| P::of(&OperatorObject(stage.object.clone()))?.call(method, arguments))
    }
}

/// A search operator with the data `S`, a part of `P`.
///
/// It dereferences to its [`Search`] stage.
pub struct Operator<S, P>(Stage<OperatorStage<S, P>>);

impl<S, P> Clone for Operator<S, P> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<S, P> fmt::Debug for Operator<S, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<S, P> From<Operator<S, P>> for Value {
    fn from(operator: Operator<S, P>) -> Self {
        operator.0.into()
    }
}

impl<S: OperatorState, P: Parent> IntoAnswer for Operator<S, P> {
    fn into_answer(self) -> Result<Value, Thrown> {
        self.0.into_answer()
    }
}

impl<S, P> Deref for Operator<S, P> {
    type Target = Builder;

    fn deref(&self) -> &Builder {
        &self.0
    }
}

impl<S: OperatorState, P: Parent> Operator<S, P> {
    fn new(builder: &Builder, state: S, parent: &Arc<StageObject>) -> Self {
        let shared = super::Shared::new(OperatorStage {
            state,
            score: None,
            parent: PhantomData,
        });
        Self(shared.handle(builder, Some(parent.clone())))
    }

    /// `getExpression()`: the operator with its parameters.
    ///
    /// # Errors
    ///
    /// What the conversion of the names and values throws.
    pub fn get_expression(&self) -> Result<Option<PhpArray>, Thrown> {
        self.0.get_expression()
    }

    /// The `$search` stage, or the compound operator, that has the operator.
    pub fn parent(&self) -> P {
        P::of(&OperatorObject(self.0.object.clone()))
            .unwrap_or_else(|| unreachable!("the parent makes the operator"))
    }

    /// `getSearchStage()`: for the methods of the `$search` stage that PHP
    /// repeats in each operator.
    pub fn search_stage(&self) -> Search {
        let mut object = &self.0.object;
        loop {
            if let Some(search) = object.stage::<SearchState>() {
                return search;
            }
            object = object
                .parent
                .as_ref()
                .unwrap_or_else(|| unreachable!("a search stage makes its operators"));
        }
    }

    fn change(&self, change: impl FnOnce(&mut S)) -> Self {
        self.0.update(|stage| change(&mut stage.state));
        self.clone()
    }
}

impl<S: Scored, P: Parent> Operator<S, P> {
    /// `boostScore($value, $path, $undefined)`: multiplies the score by a
    /// number, or by the value of a field with a default.
    #[must_use]
    pub fn boost_score(
        &self,
        value: Option<f64>,
        path: Option<&str>,
        undefined: Option<f64>,
    ) -> Self {
        let mut boost = PhpArray::new();
        for (name, value) in [
            ("value", util::nullable(value)),
            ("path", util::nullable(path)),
            ("undefined", util::nullable(undefined)),
        ] {
            if !value.is_null() {
                boost.insert(name, value);
            }
        }
        self.score(php_array! { "boost" => StdClass::object(boost) })
    }

    /// `constantScore($value)`: this score.
    #[must_use]
    pub fn constant_score(&self, value: f64) -> Self {
        self.score(php_array! { "constant" => StdClass::object(php_array! { "value" => value }) })
    }

    fn score(&self, score: PhpArray) -> Self {
        self.0.update(|stage| stage.score = Some(score));
        self.clone()
    }
}

/// The methods `boostScore` and `constantScore`, by their PHP names.
fn call_score<S: Scored, P: Parent>(
    operator: &Operator<S, P>,
    method: &str,
    arguments: &[Value],
) -> Answer {
    let a = Arguments(arguments);
    answers!(method, {
        "boostScore" => operator.boost_score(
            a.optional_float(0),
            a.optional_string(1).as_deref(),
            a.optional_float(2),
        ),
        "constantScore" => operator.constant_score(a.float(0)),
    })
}

/// `prepareFieldPath($field)` for a list of fields.
fn field_paths(builder: &Builder, fields: &[String]) -> Result<Value, Thrown> {
    let persister = builder.persister()?;
    let mut paths = PhpArray::new();
    for field in fields {
        util::push(&mut paths, persister.prepare_field_name(field)?)?;
    }
    Ok(Value::Array(paths))
}

/// `prepareFieldPath($field)`.
fn field_path(builder: &Builder, field: &str) -> Result<Value, Thrown> {
    Ok(builder.persister()?.prepare_field_name(field)?.into())
}

/// Something that has search operators: the `$search` stage, an embedded
/// document and a compound operator.
///
/// The parameters that PHP takes as optional arguments are methods of the
/// operator.
pub trait SearchOperators: Sized {
    /// The parent of the operators.
    type Parent: Parent;

    /// `addOperator($operator)`.
    #[doc(hidden)]
    fn add_operator<S: OperatorState>(&self, state: S) -> Operator<S, Self::Parent>;

    /// `autocomplete($path, ...$query)`: the words that start with the
    /// query.
    fn autocomplete(
        &self,
        path: &str,
        query: impl IntoIterator<Item = impl Into<String>>,
    ) -> Autocomplete<Self::Parent> {
        self.add_operator(AutocompleteState::new(path, query))
    }

    /// `embeddedDocument($path)`: an operator for each document of a list.
    fn embedded_document(&self, path: &str) -> EmbeddedDocument<Self::Parent> {
        self.add_operator(EmbeddedDocumentState::new(path))
    }

    /// `equals($path, $value)`: the field has this value.
    fn equals(&self, path: &str, value: impl Into<Value>) -> Equals<Self::Parent> {
        self.add_operator(EqualsState::new(path, value))
    }

    /// `exists($path)`: the document has the field.
    fn exists(&self, path: &str) -> Exists<Self::Parent> {
        self.add_operator(ExistsState::new(path))
    }

    /// `geoShape($geometry, $relation, ...$path)`: the relation of the field
    /// to a shape.
    fn geo_shape(
        &self,
        geometry: impl Into<Value>,
        relation: &str,
        path: impl IntoIterator<Item = impl Into<String>>,
    ) -> GeoShape<Self::Parent> {
        self.add_operator(GeoShapeState::new(geometry, relation, path))
    }

    /// `geoWithin(...$path)`: the field is in an area.
    fn geo_within(
        &self,
        path: impl IntoIterator<Item = impl Into<String>>,
    ) -> GeoWithin<Self::Parent> {
        self.add_operator(GeoWithinState::new(path))
    }

    /// `moreLikeThis(...$documents)`: documents like these.
    fn more_like_this(&self, documents: impl IntoArguments) -> MoreLikeThis<Self::Parent> {
        self.add_operator(MoreLikeThisState::new(documents.into_arguments()))
    }

    /// `near($origin, $pivot, ...$path)`: a number, date or point near the
    /// origin.
    fn near(
        &self,
        origin: impl Into<Value>,
        pivot: impl Into<Value>,
        path: impl IntoIterator<Item = impl Into<String>>,
    ) -> Near<Self::Parent> {
        self.add_operator(NearState::new(origin, pivot, path))
    }

    /// `phrase()`: words in this order.
    fn phrase(&self) -> Phrase<Self::Parent> {
        self.add_operator(PhraseState::default())
    }

    /// `queryString($query, $defaultPath)`: a query in the language of the
    /// server.
    fn query_string(&self, query: &str, default_path: &str) -> QueryString<Self::Parent> {
        self.add_operator(QueryStringState::new(query, default_path))
    }

    /// `range()`: a number or date between limits.
    fn range(&self) -> Range<Self::Parent> {
        self.add_operator(RangeState::default())
    }

    /// `regex()`: a regular expression.
    fn regex(&self) -> Regex<Self::Parent> {
        self.add_operator(RegexState::default())
    }

    /// `text()`: a full-text search.
    fn text(&self) -> Text<Self::Parent> {
        self.add_operator(TextState::default())
    }

    /// `wildcard()`: a pattern with `*` and `?`.
    fn wildcard(&self) -> Wildcard<Self::Parent> {
        self.add_operator(WildcardState::default())
    }
}

/// The methods of [`SearchOperators`], by their PHP names.
fn call_operators<T: SearchOperators>(target: &T, method: &str, arguments: &[Value]) -> Answer {
    let a = Arguments(arguments);
    answers!(method, {
        "autocomplete" => target.autocomplete(&a.string(0), a.strings(1)),
        "embeddedDocument" => target.embedded_document(&a.string(0)),
        "equals" => target.equals(&a.string(0), a.value(1)),
        "exists" => target.exists(&a.string(0)),
        "geoShape" => target.geo_shape(a.value(0), &a.string(1), a.strings(2)),
        "geoWithin" => target.geo_within(a.strings(0)),
        "moreLikeThis" => target.more_like_this(a.rest(0)),
        "near" => target.near(a.value(0), a.value(1), a.strings(2)),
        "phrase" => target.phrase(),
        "queryString" => target.query_string(&a.string(0), &a.string(1)),
        "range" => target.range(),
        "regex" => target.regex(),
        "text" => target.text(),
        "wildcard" => target.wildcard(),
    })
}

/// The operator that a stage has: its name and its parameters.
type OperatorParams = Arc<dyn super::AnyStage>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search`.
#[derive(Default)]
pub struct SearchState {
    index_name: String,
    count: Option<PhpArray>,
    highlight: Option<PhpArray>,
    return_stored_source: Option<bool>,
    search_before: String,
    search_after: String,
    operator: Option<OperatorParams>,
    sort: PhpArray,
}

impl StageState for SearchState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut params = PhpArray::new();
        if !self.index_name.is_empty() {
            params.insert("index", self.index_name.as_str().into());
        }
        if let Some(count) = &self.count {
            params.insert("count", StdClass::object(count.clone()));
        }
        if let Some(highlight) = &self.highlight {
            params.insert("highlight", StdClass::object(highlight.clone()));
        }
        if let Some(return_stored_source) = self.return_stored_source {
            params.insert("returnStoredSource", return_stored_source.into());
        }
        if !self.search_before.is_empty() {
            params.insert("searchBefore", self.search_before.as_str().into());
        }
        if !self.search_after.is_empty() {
            params.insert("searchAfter", self.search_after.as_str().into());
        }
        if !self.sort.is_empty() {
            let sort = builder.persister()?.prepare_sort(&self.sort)?;
            params.insert("sort", StdClass::object(sort));
        }
        if let Some(operator) = &self.operator {
            params.union(&operator.expression(builder)?.unwrap_or_default());
        }
        stage("$search", StdClass::object(params))
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        let known = answers!(method, {
            "index" => stage.index(&a.string(0)),
            "countDocuments" => stage.count_documents(&a.string(0), a.optional_int(1)),
            "highlight" => stage.highlight(&a.string(0), a.optional_int(1), a.optional_int(2)),
            "returnStoredSource" => stage.return_stored_source(a.bool(0, true)),
            "searchBefore" => stage.search_before(&a.string(0)),
            "searchAfter" => stage.search_after(&a.string(0)),
            "sort" => stage.sort(a.value(0), a.value(1)),
            "compound" => stage.compound(),
        });
        known.or_else(|| call_operators(stage, method, arguments))
    }
}

impl SearchOperators for Search {
    type Parent = Self;

    fn add_operator<S: OperatorState>(&self, state: S) -> Operator<S, Self> {
        let operator = Operator::new(self.builder(), state, &self.object);
        self.update(|search| search.operator = Some(operator.0.shared()));
        operator
    }
}

impl Search {
    /// `compound()`: a combination of operators.
    pub fn compound(&self) -> Compound {
        self.add_operator(CompoundState::default())
    }

    /// `index($name)`: the name of the search index.
    #[must_use]
    pub fn index(&self, name: &str) -> Self {
        self.update(|state| name.clone_into(&mut state.index_name))
    }

    /// `countDocuments($type, $threshold)`: `total`, or `lowerBound` with
    /// the number up to which the count is exact.
    #[must_use]
    pub fn count_documents(&self, r#type: &str, threshold: Option<i64>) -> Self {
        self.update(|state| {
            let mut count = php_array! { "type" => r#type };
            if let Some(threshold) = threshold {
                count.insert("threshold", threshold.into());
            }
            state.count = Some(count);
        })
    }

    /// `highlight($path, $maxCharsToExamine, $maxNumPassages)`: the parts of
    /// the text that match.
    #[must_use]
    pub fn highlight(
        &self,
        path: &str,
        max_chars_to_examine: Option<i64>,
        max_num_passages: Option<i64>,
    ) -> Self {
        self.update(|state| {
            let mut highlight = php_array! { "path" => path };
            if let Some(max) = max_chars_to_examine {
                highlight.insert("maxCharsToExamine", max.into());
            }
            if let Some(max) = max_num_passages {
                highlight.insert("maxNumPassages", max.into());
            }
            state.highlight = Some(highlight);
        })
    }

    /// `returnStoredSource($returnStoredSource)`: the fields that the index
    /// stores.
    #[must_use]
    pub fn return_stored_source(&self, return_stored_source: bool) -> Self {
        self.update(|state| state.return_stored_source = Some(return_stored_source))
    }

    /// `searchBefore($searchBefore)`: the results before this token.
    #[must_use]
    pub fn search_before(&self, token: &str) -> Self {
        self.update(|state| token.clone_into(&mut state.search_before))
    }

    /// `searchAfter($searchAfter)`: the results after this token.
    #[must_use]
    pub fn search_after(&self, token: &str) -> Self {
        self.update(|state| token.clone_into(&mut state.search_after))
    }

    /// `sort($fieldName, $order)` of the search: a field and its order, or
    /// an array of both and `Value::Null`.
    #[must_use]
    pub fn sort(&self, field_name: impl Into<Value>, order: impl Into<Value>) -> Self {
        self.try_update(|state, _| {
            let fields = sort_fields(&field_name.into(), order.into(), &["searchScore"])?;
            for (field, order) in fields.iter() {
                state.sort.insert(field.clone(), order.clone());
            }
            Ok(())
        })
    }
}

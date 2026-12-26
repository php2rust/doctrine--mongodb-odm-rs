//! The search operators without operators in them.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/Search/Autocomplete.php src/Aggregation/Stage/Search/Equals.php src/Aggregation/Stage/Search/Exists.php src/Aggregation/Stage/Search/GeoShape.php src/Aggregation/Stage/Search/GeoWithin.php src/Aggregation/Stage/Search/MoreLikeThis.php src/Aggregation/Stage/Search/Near.php src/Aggregation/Stage/Search/Phrase.php src/Aggregation/Stage/Search/QueryString.php src/Aggregation/Stage/Search/Range.php src/Aggregation/Stage/Search/Regex.php src/Aggregation/Stage/Search/Text.php src/Aggregation/Stage/Search/Wildcard.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use super::super::Builder;
use super::{Operator, OperatorState, Parent, Scored, call_score, field_path, field_paths};
use crate::arguments::{Answer, Arguments, answers};
use crate::query::geometry;
use crate::util;

fn strings(values: impl IntoIterator<Item = impl Into<String>>) -> Vec<String> {
    values.into_iter().map(Into::into).collect()
}

fn list(values: &[String]) -> PhpArray {
    PhpArray::list(values.iter().map(|value| value.as_str().into()))
}

/// Defines the PHP class and the name of an operator, its parameters and
/// the methods PHP calls by name.
macro_rules! operator {
    (
        $state:ident, $class:literal, $name:literal,
        |$this:ident, $builder:ident| $params:expr,
        |$operator:ident, $a:ident| { $($method:literal => $result:expr,)* }
        $(, $scored:ident)?
    ) => {
        impl OperatorState for $state {
            const CLASS: &'static str = concat!(
                "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search\\",
                $class
            );
            const NAME: &'static str = $name;

            fn params(&self, $builder: &Builder) -> Result<PhpArray, Thrown> {
                let $this = self;
                $params
            }

            fn call<P: Parent>(
                $operator: &Operator<Self, P>,
                method: &str,
                arguments: &[Value],
            ) -> Answer {
                let $a = Arguments(arguments);
                let known: Answer = answers!(method, { $($method => $result,)* });
                $(
                    let known = known.or_else(|| {
                        operator!(@call $scored, $operator, method, arguments)
                    });
                )?
                known
            }
        }

        $(impl $scored for $state {})?
    };
    (@call Scored, $operator:ident, $method:ident, $arguments:ident) => {
        call_score($operator, $method, $arguments)
    };
}

/// `fuzzy($maxEdits, $prefixLength, $maxExpansions)`.
fn fuzzy(
    max_edits: Option<i64>,
    prefix_length: Option<i64>,
    max_expansions: Option<i64>,
) -> PhpArray {
    let mut fuzzy = PhpArray::new();
    for (name, value) in [
        ("maxEdits", max_edits),
        ("prefixLength", prefix_length),
        ("maxExpansions", max_expansions),
    ] {
        if let Some(value) = value {
            fuzzy.insert(name, value.into());
        }
    }
    fuzzy
}

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\Autocomplete`.
#[derive(Debug)]
pub struct AutocompleteState {
    query: Vec<String>,
    path: String,
    token_order: String,
    fuzzy: Option<PhpArray>,
}

impl AutocompleteState {
    /// The constructor.
    pub fn new(path: &str, query: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            query: strings(query),
            path: path.to_owned(),
            token_order: String::new(),
            fuzzy: None,
        }
    }
}

operator!(
    AutocompleteState, "Autocomplete", "autocomplete",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert("query", list(&state.query).into());
        params.insert(Key::from("path"), field_path(builder, &state.path)?);
        if !state.token_order.is_empty() {
            params.insert("tokenOrder", state.token_order.as_str().into());
        }
        if let Some(fuzzy) = &state.fuzzy {
            params.insert("fuzzy", StdClass::object(fuzzy.clone()));
        }
        Ok(params)
    },
    |operator, a| {
        "query" => operator.query(a.strings(0)),
        "path" => operator.path(&a.string(0)),
        "tokenOrder" => operator.token_order(&a.string(0)),
        "fuzzy" => operator.fuzzy(a.optional_int(0), a.optional_int(1), a.optional_int(2)),
    },
    Scored
);

impl<P: Parent> Operator<AutocompleteState, P> {
    /// `query(...$query)`: the words.
    #[must_use]
    pub fn query(&self, query: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.change(|state| state.query = strings(query))
    }

    /// `path($path)`: the field.
    #[must_use]
    pub fn path(&self, path: &str) -> Self {
        self.change(|state| path.clone_into(&mut state.path))
    }

    /// `tokenOrder($order)`: `any` or `sequential`.
    #[must_use]
    pub fn token_order(&self, order: &str) -> Self {
        self.change(|state| order.clone_into(&mut state.token_order))
    }

    /// `fuzzy($maxEdits, $prefixLength, $maxExpansions)`: also similar
    /// words.
    #[must_use]
    pub fn fuzzy(
        &self,
        max_edits: Option<i64>,
        prefix_length: Option<i64>,
        max_expansions: Option<i64>,
    ) -> Self {
        self.change(|state| state.fuzzy = Some(fuzzy(max_edits, prefix_length, max_expansions)))
    }
}

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\Equals`.
#[derive(Debug)]
pub struct EqualsState {
    path: String,
    value: Value,
}

impl EqualsState {
    /// The constructor.
    pub fn new(path: &str, value: impl Into<Value>) -> Self {
        Self {
            path: path.to_owned(),
            value: value.into(),
        }
    }
}

operator!(
    EqualsState, "Equals", "equals",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert(Key::from("path"), field_path(builder, &state.path)?);
        params.insert(Key::from("value"), state.value.clone());
        Ok(params)
    },
    |operator, a| {
        "path" => operator.path(&a.string(0)),
        "value" => operator.value(a.value(0)),
    },
    Scored
);

impl<P: Parent> Operator<EqualsState, P> {
    /// `path($path)`: the field.
    #[must_use]
    pub fn path(&self, path: &str) -> Self {
        self.change(|state| path.clone_into(&mut state.path))
    }

    /// `value($value)`: the value of the field.
    #[must_use]
    pub fn value(&self, value: impl Into<Value>) -> Self {
        self.change(|state| state.value = value.into())
    }
}

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\Exists`.
#[derive(Debug)]
pub struct ExistsState(String);

impl ExistsState {
    /// The constructor.
    pub fn new(path: &str) -> Self {
        Self(path.to_owned())
    }
}

operator!(
    ExistsState,
    "Exists",
    "exists",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert(Key::from("path"), field_path(builder, &state.0)?);
        Ok(params)
    },
    |_operator, _a| {}
);

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\GeoShape`.
#[derive(Debug)]
pub struct GeoShapeState {
    path: Vec<String>,
    relation: String,
    geometry: Value,
}

impl GeoShapeState {
    /// The constructor.
    pub fn new(
        geometry: impl Into<Value>,
        relation: &str,
        path: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            path: strings(path),
            relation: relation.to_owned(),
            geometry: geometry.into(),
        }
    }
}

operator!(
    GeoShapeState, "GeoShape", "geoShape",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert(Key::from("path"), field_paths(builder, &state.path)?);
        params.insert("relation", state.relation.as_str().into());
        params.insert(Key::from("geometry"), geometry(state.geometry.clone())?);
        Ok(params)
    },
    |operator, a| {
        "path" => operator.path(a.strings(0)),
        "relation" => operator.relation(&a.string(0)),
        "geometry" => operator.geometry(a.value(0)),
    },
    Scored
);

impl<P: Parent> Operator<GeoShapeState, P> {
    /// `path(...$path)`: the fields.
    #[must_use]
    pub fn path(&self, path: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.change(|state| state.path = strings(path))
    }

    /// `relation($relation)`: `contains`, `disjoint`, `intersects` or
    /// `within`.
    #[must_use]
    pub fn relation(&self, relation: &str) -> Self {
        self.change(|state| relation.clone_into(&mut state.relation))
    }

    /// `geometry($geometry)`: the shape.
    #[must_use]
    pub fn geometry(&self, geometry: impl Into<Value>) -> Self {
        self.change(|state| state.geometry = geometry.into())
    }
}

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\GeoWithin`.
#[derive(Debug)]
pub struct GeoWithinState {
    path: Vec<String>,
    /// The bottom left and the top right corner.
    bounds: Option<[Value; 2]>,
    /// The center and the radius.
    circle: Option<[Value; 2]>,
    geometry: Value,
}

impl GeoWithinState {
    /// The constructor.
    pub fn new(path: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            path: strings(path),
            bounds: None,
            circle: None,
            geometry: Value::Null,
        }
    }
}

operator!(
    GeoWithinState, "GeoWithin", "geoWithin",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert(Key::from("path"), field_paths(builder, &state.path)?);
        if let Some([bottom_left, top_right]) = &state.bounds {
            let mut bounds = PhpArray::new();
            bounds.insert(Key::from("bottomLeft"), geometry(bottom_left.clone())?);
            bounds.insert(Key::from("topRight"), geometry(top_right.clone())?);
            params.insert("box", StdClass::object(bounds));
        }
        if let Some([center, radius]) = &state.circle {
            let mut circle = PhpArray::new();
            circle.insert(Key::from("center"), geometry(center.clone())?);
            circle.insert(Key::from("radius"), radius.clone());
            params.insert("circle", StdClass::object(circle));
        }
        if state.geometry.is_truthy() {
            params.insert(Key::from("geometry"), geometry(state.geometry.clone())?);
        }
        Ok(params)
    },
    |operator, a| {
        "path" => operator.path(a.strings(0)),
        "box" => operator.r#box(a.value(0), a.value(1)),
        "circle" => operator.circle(a.value(0), a.value(1)),
        "geometry" => operator.geometry(a.value(0)),
    },
    Scored
);

impl<P: Parent> Operator<GeoWithinState, P> {
    /// `path(...$path)`: the fields.
    #[must_use]
    pub fn path(&self, path: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.change(|state| state.path = strings(path))
    }

    /// `box($bottomLeft, $topRight)`: two points.
    #[must_use]
    pub fn r#box(&self, bottom_left: impl Into<Value>, top_right: impl Into<Value>) -> Self {
        self.change(|state| state.bounds = Some([bottom_left.into(), top_right.into()]))
    }

    /// `circle($center, $radius)`: a point and a distance in meters.
    #[must_use]
    pub fn circle(&self, center: impl Into<Value>, radius: impl Into<Value>) -> Self {
        self.change(|state| state.circle = Some([center.into(), radius.into()]))
    }

    /// `geometry($geometry)`: a polygon or more.
    #[must_use]
    pub fn geometry(&self, geometry: impl Into<Value>) -> Self {
        self.change(|state| state.geometry = geometry.into())
    }
}

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\MoreLikeThis`.
#[derive(Debug)]
pub struct MoreLikeThisState(Vec<Value>);

impl MoreLikeThisState {
    /// The constructor.
    pub const fn new(documents: Vec<Value>) -> Self {
        Self(documents)
    }
}

operator!(
    MoreLikeThisState,
    "MoreLikeThis",
    "moreLikeThis",
    |state, builder| {
        let persister = builder.persister()?;
        let mut like = PhpArray::new();
        for document in &state.0 {
            let document = match document {
                Value::Array(document) => {
                    Value::Array(persister.prepare_query_or_new_obj(document, false)?)
                }
                other => other.clone(),
            };
            util::push(&mut like, document)?;
        }
        let mut params = PhpArray::new();
        params.insert("like", like.into());
        Ok(params)
    },
    |_operator, _a| {}
);

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\Near`.
#[derive(Debug)]
pub struct NearState {
    origin: Value,
    pivot: Value,
    path: Vec<String>,
}

impl NearState {
    /// The constructor.
    pub fn new(
        origin: impl Into<Value>,
        pivot: impl Into<Value>,
        path: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            origin: origin.into(),
            pivot: pivot.into(),
            path: strings(path),
        }
    }
}

operator!(
    NearState, "Near", "near",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert(Key::from("origin"), geometry(state.origin.clone())?);
        params.insert(Key::from("pivot"), state.pivot.clone());
        params.insert(Key::from("path"), field_paths(builder, &state.path)?);
        Ok(params)
    },
    |operator, a| {
        "origin" => operator.origin(a.value(0)),
        "pivot" => operator.pivot(a.value(0)),
        "path" => operator.path(a.strings(0)),
    },
    Scored
);

impl<P: Parent> Operator<NearState, P> {
    /// `origin($origin)`: a number, a date or a point.
    #[must_use]
    pub fn origin(&self, origin: impl Into<Value>) -> Self {
        self.change(|state| state.origin = origin.into())
    }

    /// `pivot($pivot)`: the distance with half of the score.
    #[must_use]
    pub fn pivot(&self, pivot: impl Into<Value>) -> Self {
        self.change(|state| state.pivot = pivot.into())
    }

    /// `path(...$path)`: the fields.
    #[must_use]
    pub fn path(&self, path: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.change(|state| state.path = strings(path))
    }
}

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\Phrase`.
#[derive(Debug, Default)]
pub struct PhraseState {
    query: Vec<String>,
    path: Vec<String>,
    slop: Option<i64>,
}

operator!(
    PhraseState, "Phrase", "phrase",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert("query", list(&state.query).into());
        params.insert(Key::from("path"), field_paths(builder, &state.path)?);
        if let Some(slop) = state.slop {
            params.insert("slop", slop.into());
        }
        Ok(params)
    },
    |operator, a| {
        "query" => operator.query(a.strings(0)),
        "path" => operator.path(a.strings(0)),
        "slop" => operator.slop(a.int(0)),
    },
    Scored
);

impl<P: Parent> Operator<PhraseState, P> {
    /// `query(...$query)`: the phrases.
    #[must_use]
    pub fn query(&self, query: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.change(|state| state.query = strings(query))
    }

    /// `path(...$path)`: the fields.
    #[must_use]
    pub fn path(&self, path: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.change(|state| state.path = strings(path))
    }

    /// `slop($slop)`: the permitted distance between the words.
    #[must_use]
    pub fn slop(&self, slop: i64) -> Self {
        self.change(|state| state.slop = Some(slop))
    }
}

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\QueryString`.
#[derive(Debug)]
pub struct QueryStringState {
    query: String,
    default_path: String,
}

impl QueryStringState {
    /// The constructor.
    pub fn new(query: &str, default_path: &str) -> Self {
        Self {
            query: query.to_owned(),
            default_path: default_path.to_owned(),
        }
    }
}

operator!(
    QueryStringState, "QueryString", "queryString",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert("query", state.query.as_str().into());
        params.insert(
            Key::from("defaultPath"),
            field_path(builder, &state.default_path)?,
        );
        Ok(params)
    },
    |operator, a| {
        "query" => operator.query(&a.string(0)),
        "defaultPath" => operator.default_path(&a.string(0)),
    },
    Scored
);

impl<P: Parent> Operator<QueryStringState, P> {
    /// `query($query)`.
    #[must_use]
    pub fn query(&self, query: &str) -> Self {
        self.change(|state| query.clone_into(&mut state.query))
    }

    /// `defaultPath($defaultPath)`: the field for the parts without one.
    #[must_use]
    pub fn default_path(&self, path: &str) -> Self {
        self.change(|state| path.clone_into(&mut state.default_path))
    }
}

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\Range`.
///
/// Upstream has only one flag for both limits: the last call decides
/// whether both are included (`gt(1)->lte(5)` gives `gte` and `lte`).
#[derive(Debug, Default)]
pub struct RangeState {
    lower: Value,
    upper: Value,
    include_bounds: bool,
    path: Vec<String>,
}

operator!(
    RangeState, "Range", "range",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert(Key::from("path"), field_paths(builder, &state.path)?);
        if !state.lower.is_null() {
            let name = if state.include_bounds { "gte" } else { "gt" };
            params.insert(name, state.lower.clone());
        }
        if !state.upper.is_null() {
            let name = if state.include_bounds { "lte" } else { "lt" };
            params.insert(name, state.upper.clone());
        }
        Ok(params)
    },
    |operator, a| {
        "gt" => operator.gt(a.value(0)),
        "gte" => operator.gte(a.value(0)),
        "lt" => operator.lt(a.value(0)),
        "lte" => operator.lte(a.value(0)),
        "path" => operator.path(a.strings(0)),
    },
    Scored
);

impl<P: Parent> Operator<RangeState, P> {
    /// `gt($value)`.
    #[must_use]
    pub fn gt(&self, value: impl Into<Value>) -> Self {
        self.change(|state| {
            state.lower = value.into();
            state.include_bounds = false;
        })
    }

    /// `gte($value)`.
    #[must_use]
    pub fn gte(&self, value: impl Into<Value>) -> Self {
        self.change(|state| {
            state.lower = value.into();
            state.include_bounds = true;
        })
    }

    /// `lt($value)`.
    #[must_use]
    pub fn lt(&self, value: impl Into<Value>) -> Self {
        self.change(|state| {
            state.upper = value.into();
            state.include_bounds = false;
        })
    }

    /// `lte($value)`.
    #[must_use]
    pub fn lte(&self, value: impl Into<Value>) -> Self {
        self.change(|state| {
            state.upper = value.into();
            state.include_bounds = true;
        })
    }

    /// `path(...$path)`: the fields.
    #[must_use]
    pub fn path(&self, path: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.change(|state| state.path = strings(path))
    }
}

/// The parameters of `regex` and `wildcard`.
#[derive(Debug, Default)]
struct Pattern {
    query: Vec<String>,
    path: Vec<String>,
    allow_analyzed_field: Option<bool>,
}

impl Pattern {
    fn params(&self, builder: &Builder) -> Result<PhpArray, Thrown> {
        let mut params = PhpArray::new();
        params.insert("query", list(&self.query).into());
        params.insert(Key::from("path"), field_paths(builder, &self.path)?);
        if let Some(allow) = self.allow_analyzed_field {
            params.insert("allowAnalyzedField", allow.into());
        }
        Ok(params)
    }
}

macro_rules! pattern_operator {
    ($state:ident, $class:literal, $name:literal) => {
        #[doc = concat!("`Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Search\\", $class, "`.")]
        #[derive(Debug, Default)]
        pub struct $state(Pattern);

        operator!(
            $state, $class, $name,
            |state, builder| state.0.params(builder),
            |operator, a| {
                "query" => operator.query(a.strings(0)),
                "path" => operator.path(a.strings(0)),
                "allowAnalyzedField" => operator.allow_analyzed_field(a.bool(0, true)),
            },
            Scored
        );

        impl<P: Parent> Operator<$state, P> {
            /// `query(...$query)`: the patterns.
            #[must_use]
            pub fn query(&self, query: impl IntoIterator<Item = impl Into<String>>) -> Self {
                self.change(|state| state.0.query = strings(query))
            }

            /// `path(...$path)`: the fields.
            #[must_use]
            pub fn path(&self, path: impl IntoIterator<Item = impl Into<String>>) -> Self {
                self.change(|state| state.0.path = strings(path))
            }

            /// `allowAnalyzedField($allowAnalyzedField)`: also for a field
            /// that the index splits into words.
            #[must_use]
            pub fn allow_analyzed_field(&self, allow: bool) -> Self {
                self.change(|state| state.0.allow_analyzed_field = Some(allow))
            }
        }
    };
}

pattern_operator!(RegexState, "Regex", "regex");
pattern_operator!(WildcardState, "Wildcard", "wildcard");

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Search\Text`.
#[derive(Debug, Default)]
pub struct TextState {
    query: Vec<String>,
    path: Vec<String>,
    fuzzy: Option<PhpArray>,
    synonyms: String,
}

operator!(
    TextState, "Text", "text",
    |state, builder| {
        let mut params = PhpArray::new();
        params.insert("query", list(&state.query).into());
        params.insert(Key::from("path"), field_paths(builder, &state.path)?);
        if let Some(fuzzy) = &state.fuzzy {
            params.insert("fuzzy", StdClass::object(fuzzy.clone()));
        }
        if !state.synonyms.is_empty() {
            params.insert("synonyms", state.synonyms.as_str().into());
        }
        Ok(params)
    },
    |operator, a| {
        "query" => operator.query(a.strings(0)),
        "path" => operator.path(a.strings(0)),
        "fuzzy" => operator.fuzzy(a.optional_int(0), a.optional_int(1), a.optional_int(2)),
        "synonyms" => operator.synonyms(&a.string(0)),
    },
    Scored
);

impl<P: Parent> Operator<TextState, P> {
    /// `query(...$query)`: the words.
    #[must_use]
    pub fn query(&self, query: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.change(|state| state.query = strings(query))
    }

    /// `path(...$path)`: the fields.
    #[must_use]
    pub fn path(&self, path: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.change(|state| state.path = strings(path))
    }

    /// `fuzzy($maxEdits, $prefixLength, $maxExpansions)`: also similar
    /// words.
    #[must_use]
    pub fn fuzzy(
        &self,
        max_edits: Option<i64>,
        prefix_length: Option<i64>,
        max_expansions: Option<i64>,
    ) -> Self {
        self.change(|state| state.fuzzy = Some(fuzzy(max_edits, prefix_length, max_expansions)))
    }

    /// `synonyms($synonyms)`: the name of the synonym list of the index.
    #[must_use]
    pub fn synonyms(&self, synonyms: &str) -> Self {
        self.change(|state| synonyms.clone_into(&mut state.synonyms))
    }
}

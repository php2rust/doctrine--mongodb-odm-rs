//! `$vectorSearch`.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/VectorSearch.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::Binary;

use super::{Builder, Stage, StageState, stage};
use crate::arguments::{Answer, Arguments, answers};
use crate::{mongodb_exception, query, types, util};

/// `Binary::TYPE_VECTOR`.
const BINARY_TYPE_VECTOR: u8 = 9;

/// A `$vectorSearch` stage.
pub type VectorSearch = Stage<VectorSearchState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\VectorSearch`.
#[derive(Debug, Default)]
pub struct VectorSearchState {
    exact: Option<bool>,
    filter: Value,
    index: Option<String>,
    limit: Option<i64>,
    model: Option<String>,
    num_candidates: Option<i64>,
    path: Option<String>,
    query: Option<String>,
    query_vector: Option<Value>,
}

impl StageState for VectorSearchState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\VectorSearch";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut params = PhpArray::new();
        let mut set = |name: &str, value: Value| {
            if !value.is_null() {
                params.insert(name, value);
            }
        };
        set("exact", util::nullable(self.exact));
        set(
            "filter",
            match query::Expr::of(&self.filter) {
                Some(filter) => filter.get_query()?.into(),
                None => self.filter.clone(),
            },
        );
        set("index", util::nullable(self.index.as_deref()));
        set("limit", util::nullable(self.limit));
        set("model", util::nullable(self.model.as_deref()));
        set("numCandidates", util::nullable(self.num_candidates));
        if let Some(path) = &self.path {
            set(
                "path",
                builder.persister()?.prepare_field_name(path)?.into(),
            );
        }
        set("query", util::nullable(self.query.as_deref()));
        if let Some(vector) = &self.query_vector {
            let mapping = builder
                .class()
                .get_field_mapping(self.path.as_deref().unwrap_or_default());
            let r#type = mapping
                .ok()
                .and_then(|mapping| util::string(&mapping, "type"))
                .unwrap_or_else(|| types::RAW.to_owned());
            set(
                "queryVector",
                types::get_type(&r#type)?.convert_to_database_value(vector)?,
            );
        }
        stage("$vectorSearch", params)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "exact" => stage.exact(a.bool(0, false)),
            "filter" => stage.filter(a.value(0)),
            "index" => stage.index(&a.string(0)),
            "limit" => stage.limit(a.int(0)),
            "model" => stage.model(&a.string(0)),
            "numCandidates" => stage.num_candidates(a.int(0)),
            "path" => stage.path(&a.string(0)),
            "query" => stage.query(&a.string(0)),
            "queryVector" => stage.query_vector(a.value(0)),
        })
    }
}

/// The errors of the checks between the settings.
fn invalid(message: &str) -> Thrown {
    mongodb_exception::invalid_argument(message)
}

const EXACT_AND_CANDIDATES: &str =
    "Cannot use numCandidates() with exact(true) in the same $vectorSearch stage.";
const QUERY_AND_VECTOR: &str =
    "Cannot use both query() and queryVector() in the same $vectorSearch stage.";

impl Stage<VectorSearchState> {
    /// `exact($exact)`: compares all vectors.
    #[must_use]
    pub fn exact(&self, exact: bool) -> Self {
        self.try_update(|state, _| {
            if exact && state.num_candidates.is_some() {
                return Err(invalid(EXACT_AND_CANDIDATES));
            }
            state.exact = Some(exact);
            Ok(())
        })
    }

    /// `filter($filter)`: an array or a query expression.
    #[must_use]
    pub fn filter(&self, filter: impl Into<Value>) -> Self {
        self.update(|state| state.filter = filter.into())
    }

    /// `index($index)`: the name of the search index.
    #[must_use]
    pub fn index(&self, index: &str) -> Self {
        self.update(|state| state.index = Some(index.to_owned()))
    }

    /// `limit($limit)`: the number of results.
    #[must_use]
    pub fn limit(&self, limit: i64) -> Self {
        self.update(|state| state.limit = Some(limit))
    }

    /// `model($model)`: the model that makes the vector of the query.
    #[must_use]
    pub fn model(&self, model: &str) -> Self {
        self.update(|state| state.model = Some(model.to_owned()))
    }

    /// `numCandidates($numCandidates)`: the number of vectors to compare.
    #[must_use]
    pub fn num_candidates(&self, num_candidates: i64) -> Self {
        self.try_update(|state, _| {
            if state.exact == Some(true) {
                return Err(invalid(EXACT_AND_CANDIDATES));
            }
            state.num_candidates = Some(num_candidates);
            Ok(())
        })
    }

    /// `path($path)`: the field with the vector.
    #[must_use]
    pub fn path(&self, path: &str) -> Self {
        self.update(|state| state.path = Some(path.to_owned()))
    }

    /// `query($query)`: a text, for an index that makes the vectors.
    #[must_use]
    pub fn query(&self, query: &str) -> Self {
        self.try_update(|state, _| {
            if state.query_vector.is_some() {
                return Err(invalid(QUERY_AND_VECTOR));
            }
            state.query = Some(query.to_owned());
            Ok(())
        })
    }

    /// `queryVector($queryVector)`: a list of numbers or a vector
    /// `Binary`.
    #[must_use]
    pub fn query_vector(&self, vector: impl Into<Value>) -> Self {
        let vector = vector.into();
        self.try_update(|state, _| {
            if state.query.is_some() {
                return Err(invalid(QUERY_AND_VECTOR));
            }
            if let Value::Array(numbers) = &vector {
                if numbers.is_empty() {
                    return Err(invalid("Query vector cannot be an empty array."));
                }
                if !numbers.is_list() {
                    return Err(invalid(
                        "Query vector must be a list of numbers, got an associative array.",
                    ));
                }
            }
            if let Some(binary) = vector
                .as_object()
                .and_then(|object| object.downcast_ref::<Binary>())
                && binary.subtype() != BINARY_TYPE_VECTOR
            {
                return Err(mongodb_exception::invalid_argument(format!(
                    "Binary query vector must be of type 9 (Vector), got {}.",
                    binary.subtype()
                )));
            }
            state.query_vector = Some(vector);
            Ok(())
        })
    }
}

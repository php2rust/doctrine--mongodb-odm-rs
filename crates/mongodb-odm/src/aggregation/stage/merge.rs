//! `$merge`.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/Merge.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};

use super::simple::collection_class;
use super::{Builder, Pipeline, Stage, StageState, stage};
use crate::arguments::{Answer, Arguments, answers};

/// A `$merge` stage.
pub type Merge = Stage<MergeState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Merge`.
#[derive(Debug, Default)]
pub struct MergeState {
    into: Value,
    on: Vec<String>,
    variables: PhpArray,
    when_matched: Option<Pipeline>,
    when_not_matched: Option<String>,
}

impl MergeState {
    /// The constructor.
    pub fn new() -> Self {
        Self::default()
    }
}

impl StageState for MergeState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Merge";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut params = php_array! { "into" => self.into.clone() };
        match self.on.as_slice() {
            [] => {}
            [field] => {
                params.insert("on", field.as_str().into());
            }
            fields => {
                params.insert(
                    "on",
                    PhpArray::list(fields.iter().map(|field| field.as_str().into())).into(),
                );
            }
        }
        if !self.variables.is_empty() {
            params.insert("let", self.variables.clone().into());
        }
        match &self.when_matched {
            Some(Pipeline::Value(value)) if !value.is_truthy() => {}
            Some(when_matched) => {
                params.insert("whenMatched", when_matched.value()?);
            }
            None => {}
        }
        if let Some(when_not_matched) = self.when_not_matched.as_deref().filter(|w| !w.is_empty()) {
            params.insert("whenNotMatched", when_not_matched.into());
        }
        stage("$merge", StdClass::object(params))
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "into" => stage.into_collection(a.value(0)),
            "let" => stage.r#let(a.array(0)),
            "on" => stage.on(a.strings(0)),
            "whenMatched" => stage.when_matched(a.value(0)),
            "whenNotMatched" => stage.when_not_matched(&a.string(0)),
        })
    }
}

impl Stage<MergeState> {
    /// `into($collection)`: a document class, the name of a collection or an
    /// array for the server.
    #[must_use]
    #[expect(
        clippy::wrong_self_convention,
        reason = "upstream's name `into()`, which is an option of the stage"
    )]
    pub fn into_collection(&self, collection: impl Into<Value>) -> Self {
        let collection = collection.into();
        self.try_update(|state, builder| {
            state.into = collection_class(builder, &collection)?
                .map_or(collection, |class| class.get_collection().into());
            Ok(())
        })
    }

    /// `let($let)`: the variables for the pipeline of `whenMatched()`.
    #[must_use]
    pub fn r#let(&self, variables: PhpArray) -> Self {
        self.update(|state| state.variables = variables)
    }

    /// `on(...$fields)`: the fields that identify a document.
    #[must_use]
    pub fn on(&self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.update(|state| state.on = fields.into_iter().map(Into::into).collect())
    }

    /// `whenMatched($whenMatched)`: the name of an action, or a pipeline (a
    /// builder, a stage of a builder or an array of stages).
    #[must_use]
    pub fn when_matched(&self, when_matched: impl Into<Value>) -> Self {
        let when_matched = when_matched.into();
        self.try_update(|state, builder| {
            state.when_matched = Some(Pipeline::new(when_matched, builder, "$merge whenMatched")?);
            Ok(())
        })
    }

    /// `whenNotMatched($whenNotMatched)`: the name of an action.
    #[must_use]
    pub fn when_not_matched(&self, when_not_matched: &str) -> Self {
        self.update(|state| state.when_not_matched = Some(when_not_matched.to_owned()))
    }
}

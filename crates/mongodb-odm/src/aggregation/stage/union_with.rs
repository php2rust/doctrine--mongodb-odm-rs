//! `$unionWith`.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/UnionWith.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};

use super::simple::collection_class;
use super::{Builder, Pipeline, Stage, StageState, stage};
use crate::arguments::{Answer, Arguments, answers};

/// A `$unionWith` stage.
pub type UnionWith = Stage<UnionWithState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\UnionWith`.
#[derive(Debug)]
pub struct UnionWithState {
    collection: String,
    pipeline: Option<Pipeline>,
}

impl UnionWithState {
    /// `new UnionWith($builder, $dm, $collection)`: a document class or the
    /// name of a collection.
    pub fn new(builder: &Builder, collection: &str) -> Self {
        Self {
            collection: collection_class(builder, &collection.into())
                .ok()
                .flatten()
                .map_or_else(|| collection.to_owned(), |class| class.get_collection()),
            pipeline: None,
        }
    }
}

impl StageState for UnionWithState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\UnionWith";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut params = php_array! { "coll" => self.collection.as_str() };
        match &self.pipeline {
            Some(Pipeline::Value(value)) if !value.is_truthy() => {}
            Some(pipeline) => {
                params.insert("pipeline", pipeline.value()?);
            }
            None => {}
        }
        stage("$unionWith", StdClass::object(params))
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "pipeline" => stage.pipeline(a.value(0)),
        })
    }
}

impl Stage<UnionWithState> {
    /// `pipeline($pipeline)`: a builder, a stage of a builder or an array of
    /// stages.
    #[must_use]
    pub fn pipeline(&self, pipeline: impl Into<Value>) -> Self {
        let pipeline = pipeline.into();
        self.try_update(|state, builder| {
            state.pipeline = Some(Pipeline::new(pipeline, builder, "$unionWith")?);
            Ok(())
        })
    }
}

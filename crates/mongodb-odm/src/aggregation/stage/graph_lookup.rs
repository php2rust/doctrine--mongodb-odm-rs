//! `$graphLookup`.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/GraphLookup.php src/Aggregation/Stage/GraphLookup/MatchStage.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle shared by every variable that holds it"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use super::lookup::{referenced_field_name, target_class};
use super::match_stage::{WithQuery, call_query};
use super::operator_stages::convert_expression;
use super::simple::collection_class;
use super::{Builder, Shared, Stage, StageState, stage};
use crate::arguments::{Answer, Arguments, answers};
use crate::mapping::class_metadata::ClassMetadata;
use crate::mapping::mapping_exception;
use crate::{query, util};

/// A `$graphLookup` stage.
pub type GraphLookup = Stage<GraphLookupState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\GraphLookup`.
pub struct GraphLookupState {
    from: String,
    start_with: Value,
    connect_from_field: Option<String>,
    connect_to_field: Option<String>,
    alias: Option<String>,
    max_depth: Option<i64>,
    depth_field: Option<String>,
    restrict_search_with_match: Arc<Shared<GraphLookupMatchState>>,
    target_class: Option<Arc<ClassMetadata>>,
}

impl GraphLookupState {
    /// The state before [`Stage::from`].
    pub fn new(builder: &Builder) -> Self {
        Self {
            from: String::new(),
            start_with: Value::Null,
            connect_from_field: None,
            connect_to_field: None,
            alias: None,
            max_depth: None,
            depth_field: None,
            restrict_search_with_match: Shared::new(GraphLookupMatchState(builder.match_expr())),
            target_class: None,
        }
    }

    /// `convertTargetFieldName($fieldName)`.
    fn target_field_name(&self, builder: &Builder, field: &str) -> Result<String, Thrown> {
        match &self.target_class {
            Some(class) => builder.persister_of(class)?.prepare_field_name(field),
            None => Ok(field.to_owned()),
        }
    }

    fn set_connect_from_field(&mut self, builder: &Builder, field: &str) -> Result<(), Thrown> {
        let name = match &self.target_class {
            None => field.to_owned(),
            Some(class) if !class.read().has_reference(field) => {
                self.target_field_name(builder, field)?
            }
            Some(class) => {
                let mapping = class.get_field_mapping(field)?;
                if util::string(&mapping, "targetDocument").as_deref() != Some(class.name()) {
                    return Err(
                        mapping_exception::connect_from_field_must_reference_same_document(field),
                    );
                }
                referenced_field_name(builder.class(), class, field, &mapping)?
            }
        };
        self.connect_from_field = Some(name);
        Ok(())
    }

    /// `fromReference($fieldName)`.
    fn set_from_reference(&mut self, builder: &Builder, field: &str) -> Result<(), Thrown> {
        let mapping = builder.class().get_field_mapping(field)?;
        let target = target_class(builder, &mapping)?;
        self.from = target.get_collection();
        self.target_class = Some(target.clone());
        let name = referenced_field_name(builder.class(), &target, field, &mapping)?;
        self.start_with = format!("${name}").into();
        self.connect_to_field = Some(self.target_field_name(builder, "_id")?);
        // A self-reference in both directions, so the field to connect from
        // is known.
        if target.name() == builder.class().name() {
            self.set_connect_from_field(builder, &name)?;
        }
        Ok(())
    }
}

impl StageState for GraphLookupState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\GraphLookup";

    fn expression(&self, builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let restrict = self.restrict_search_with_match.state().0.get_query()?;
        let mut lookup = PhpArray::new();
        lookup.insert("from", self.from.as_str().into());
        lookup.insert(
            Key::from("startWith"),
            convert_expression(builder, &self.start_with)?,
        );
        for (name, value) in [
            ("connectFromField", &self.connect_from_field),
            ("connectToField", &self.connect_to_field),
            ("as", &self.alias),
        ] {
            lookup.insert(Key::from(name), util::nullable(value.as_deref()));
        }
        lookup.insert(
            Key::from("restrictSearchWithMatch"),
            if restrict.is_empty() {
                StdClass::object(restrict)
            } else {
                Value::Array(restrict)
            },
        );
        if let Some(depth) = self.max_depth {
            lookup.insert("maxDepth", depth.into());
        }
        if let Some(field) = &self.depth_field {
            lookup.insert("depthField", field.as_str().into());
        }
        stage("$graphLookup", lookup)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "alias" => stage.alias(&a.string(0)),
            "connectFromField" => stage.connect_from_field(&a.string(0)),
            "connectToField" => stage.connect_to_field(&a.string(0)),
            "depthField" => stage.depth_field(&a.string(0)),
            "from" => stage.from(&a.string(0)),
            "maxDepth" => stage.max_depth(a.int(0)),
            "restrictSearchWithMatch" => stage.restrict_search_with_match(),
            "startWith" => stage.start_with(a.value(0)),
        })
    }
}

impl Stage<GraphLookupState> {
    /// `alias($alias)`: the field for the documents found.
    #[must_use]
    pub fn alias(&self, alias: &str) -> Self {
        self.update(|state| state.alias = Some(alias.to_owned()))
    }

    /// `connectFromField($connectFromField)`: the field whose value the next
    /// step looks for.
    #[must_use]
    pub fn connect_from_field(&self, field: &str) -> Self {
        self.try_update(|state, builder| state.set_connect_from_field(builder, field))
    }

    /// `connectToField($connectToField)`: the field to compare with.
    #[must_use]
    pub fn connect_to_field(&self, field: &str) -> Self {
        self.try_update(|state, builder| {
            state.connect_to_field = Some(state.target_field_name(builder, field)?);
            Ok(())
        })
    }

    /// `depthField($depthField)`: the field for the number of steps.
    #[must_use]
    pub fn depth_field(&self, field: &str) -> Self {
        self.update(|state| state.depth_field = Some(field.to_owned()))
    }

    /// `from($from)`: a reference of the class, a document class or the name
    /// of a collection.
    #[must_use]
    pub fn from(&self, from: &str) -> Self {
        self.try_update(|state, builder| {
            if builder.class().read().has_reference(from) {
                return state.set_from_reference(builder, from);
            }
            match collection_class(builder, &from.into())? {
                Some(class) => {
                    state.from = class.get_collection();
                    state.target_class = Some(class);
                }
                None => from.clone_into(&mut state.from),
            }
            Ok(())
        })
    }

    /// `maxDepth($maxDepth)`: the largest number of steps.
    #[must_use]
    pub fn max_depth(&self, depth: i64) -> Self {
        self.update(|state| state.max_depth = Some(depth))
    }

    /// `restrictSearchWithMatch()`: criteria for the documents of the
    /// search.
    pub fn restrict_search_with_match(&self) -> GraphLookupMatch {
        let part = self.state().restrict_search_with_match.clone();
        self.part(&part)
    }

    /// `startWith($expression)`: the first value to look for.
    #[must_use]
    pub fn start_with(&self, expression: impl Into<Value>) -> Self {
        self.update(|state| state.start_with = expression.into())
    }
}

/// The criteria of a `$graphLookup` stage.
pub type GraphLookupMatch = Stage<GraphLookupMatchState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\GraphLookup\MatchStage`.
#[derive(Debug)]
pub struct GraphLookupMatchState(query::Expr);

impl StageState for GraphLookupMatchState {
    const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\GraphLookup\\MatchStage";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        self.0.get_query().map(Some)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        call_query(stage, method, arguments)
            .or_else(|| GraphLookupState::call(&stage.graph_lookup(), method, arguments))
    }
}

impl WithQuery for GraphLookupMatchState {
    fn query(&mut self) -> &mut query::Expr {
        &mut self.0
    }
}

impl Stage<GraphLookupMatchState> {
    /// The `$graphLookup` stage. In PHP this class repeats the methods of
    /// that stage.
    pub fn graph_lookup(&self) -> GraphLookup {
        self.parent()
    }
}

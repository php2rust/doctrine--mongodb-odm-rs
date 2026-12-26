//! `$lookup`.
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Stage/Lookup.php

#![expect(clippy::disallowed_types, reason = "the metadata of a class is shared")]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};

use super::simple::collection_class;
use super::{Builder, Pipeline, Stage, StageState, stage};
use crate::arguments::{Answer, Arguments, answers};
use crate::mapping::class_metadata::{
    ClassMetadata, REFERENCE_STORE_AS_ID, REFERENCE_STORE_AS_REF,
};
use crate::mapping::mapping_exception;
use crate::{hydrator, util};

/// A `$lookup` stage.
pub type Lookup = Stage<LookupState>;

/// `Doctrine\ODM\MongoDB\Aggregation\Stage\Lookup`.
#[derive(Debug, Default)]
pub struct LookupState {
    target_class: Option<Arc<ClassMetadata>>,
    from: String,
    local_field: Option<String>,
    foreign_field: Option<String>,
    alias: Option<String>,
    variables: PhpArray,
    pipeline: Option<Pipeline>,
    exclude_local_and_foreign_field: bool,
}

/// The class of the documents that a reference names.
pub(super) fn target_class(
    builder: &Builder,
    mapping: &PhpArray,
) -> Result<Arc<ClassMetadata>, Thrown> {
    builder
        .dm()
        .get_class_metadata(&util::string(mapping, "targetDocument").unwrap_or_default())
}

/// `getReferencedFieldName($fieldName, $mapping)`: the field of the owning
/// side that has the identifier.
pub(super) fn referenced_field_name(
    class: &ClassMetadata,
    target_class: &ClassMetadata,
    field_name: &str,
    mapping: &PhpArray,
) -> Result<String, Thrown> {
    let owning_side;
    let mapping = if util::not_empty(mapping, "isOwningSide") {
        mapping
    } else {
        let mapped_by =
            util::string(mapping, "mappedBy").filter(|_| !util::isset(mapping, "repositoryMethod"));
        let Some(mapped_by) = mapped_by else {
            return Err(mapping_exception::repository_method_lookup_not_allowed(
                class.name(),
                field_name,
            ));
        };
        owning_side = target_class.get_field_mapping(&mapped_by)?;
        &owning_side
    };
    let store_as = util::string(mapping, "storeAs").unwrap_or_default();
    if store_as != REFERENCE_STORE_AS_ID && store_as != REFERENCE_STORE_AS_REF {
        return Err(mapping_exception::cannot_lookup_db_ref_reference(
            class.name(),
            field_name,
        ));
    }
    Ok(hydrator::get_reference_field_name(
        &store_as,
        &util::string(mapping, "name").unwrap_or_default(),
    ))
}

fn prepare_field_name(
    builder: &Builder,
    field_name: &str,
    class: Option<&Arc<ClassMetadata>>,
) -> Result<String, Thrown> {
    match class {
        Some(class) => builder.persister_of(class)?.prepare_field_name(field_name),
        None => Ok(field_name.to_owned()),
    }
}

impl LookupState {
    /// The state before [`Stage::from`].
    pub fn new() -> Self {
        Self::default()
    }

    /// `fromReference($fieldName)`.
    fn set_from_reference(&mut self, builder: &Builder, field_name: &str) -> Result<(), Thrown> {
        let class = builder.class();
        let mapping = class.get_field_mapping(field_name)?;
        let target = target_class(builder, &mapping)?;
        self.from = target.get_collection();
        self.target_class = Some(target.clone());
        let name = referenced_field_name(class, &target, field_name, &mapping)?;
        let (local, foreign) = if util::not_empty(&mapping, "isOwningSide") {
            (name.as_str(), "_id")
        } else {
            self.alias = Some(field_name.to_owned());
            ("_id", name.as_str())
        };
        self.local_field = Some(prepare_field_name(builder, local, Some(class))?);
        self.foreign_field = Some(prepare_field_name(builder, foreign, Some(&target))?);
        Ok(())
    }
}

impl StageState for LookupState {
    const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Stage\\Lookup";

    fn expression(&self, _builder: &Builder) -> Result<Option<PhpArray>, Thrown> {
        let mut lookup = php_array! { "from" => self.from.as_str() };
        if let Some(alias) = &self.alias {
            lookup.insert("as", alias.as_str().into());
        }
        if !self.exclude_local_and_foreign_field {
            if let Some(field) = &self.local_field {
                lookup.insert("localField", field.as_str().into());
            }
            if let Some(field) = &self.foreign_field {
                lookup.insert("foreignField", field.as_str().into());
            }
        }
        if !self.variables.is_empty() {
            lookup.insert("let", self.variables.clone().into());
        }
        if let Some(pipeline) = &self.pipeline {
            lookup.insert("pipeline", pipeline.value()?);
        }
        stage("$lookup", lookup)
    }

    fn call(stage: &Stage<Self>, method: &str, arguments: &[Value]) -> Answer {
        let a = Arguments(arguments);
        answers!(method, {
            "alias" => stage.alias(&a.string(0)),
            "from" => stage.from(&a.string(0)),
            "localField" => stage.local_field(&a.string(0)),
            "foreignField" => stage.foreign_field(&a.string(0)),
            "let" => stage.r#let(a.array(0)),
            "pipeline" => stage.pipeline(a.value(0)),
            "excludeLocalAndForeignField" => stage.exclude_local_and_foreign_field(),
        })
    }
}

impl Stage<LookupState> {
    /// `alias($alias)`: the field for the documents found.
    #[must_use]
    pub fn alias(&self, alias: &str) -> Self {
        self.update(|state| state.alias = Some(alias.to_owned()))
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

    /// `localField($localField)`: the field of the documents of the
    /// pipeline.
    #[must_use]
    pub fn local_field(&self, field: &str) -> Self {
        self.try_update(|state, builder| {
            state.local_field = Some(prepare_field_name(builder, field, Some(builder.class()))?);
            Ok(())
        })
    }

    /// `foreignField($foreignField)`: the field of the documents to find.
    #[must_use]
    pub fn foreign_field(&self, field: &str) -> Self {
        self.try_update(|state, builder| {
            state.foreign_field = Some(prepare_field_name(
                builder,
                field,
                state.target_class.as_ref(),
            )?);
            Ok(())
        })
    }

    /// `let($let)`: the variables for the pipeline.
    #[must_use]
    pub fn r#let(&self, variables: PhpArray) -> Self {
        self.update(|state| state.variables = variables)
    }

    /// `pipeline($pipeline)`: a builder, a stage of a builder or an array of
    /// stages.
    #[must_use]
    pub fn pipeline(&self, pipeline: impl Into<Value>) -> Self {
        let pipeline = pipeline.into();
        self.try_update(|state, builder| {
            state.pipeline = Some(Pipeline::new(pipeline, builder, "$lookup")?);
            Ok(())
        })
    }

    /// `excludeLocalAndForeignField()`: for a pipeline that has the
    /// condition.
    #[must_use]
    pub fn exclude_local_and_foreign_field(&self) -> Self {
        self.update(|state| state.exclude_local_and_foreign_field = true)
    }
}

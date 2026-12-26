//! `ReferencePrimer`: it loads the references of documents with one query
//! for each class.
//!
//! Upstream: doctrine/mongodb-odm src/Query/ReferencePrimer.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

use super::Builder;
use crate::document_manager::DocumentManager;
use crate::hydrator::get_reference_id;
use crate::mapping::class_metadata::{ClassMetadata, MANY, ONE, REFERENCE_STORE_AS_ID};
use crate::persistent_collection::PersistentCollection;
use crate::unit_of_work::{Hints, serialize_id};
use crate::{mongodb_exception, util};

type PrimerFunction = dyn Fn(&Arc<DocumentManager>, &Arc<ClassMetadata>, &[Value], &Hints) -> Result<(), Thrown>
    + Send
    + Sync;

/// A `$primer`: it loads the documents of a class with the identifiers.
#[derive(Clone)]
pub struct Primer(Arc<PrimerFunction>);

impl fmt::Debug for Primer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Primer").finish_non_exhaustive()
    }
}

impl Primer {
    /// The primer that calls `function` with the document manager, the
    /// class, the identifiers and the hints of the query.
    pub fn new(
        function: impl Fn(
            &Arc<DocumentManager>,
            &Arc<ClassMetadata>,
            &[Value],
            &Hints,
        ) -> Result<(), Thrown>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self(Arc::new(function))
    }
}

/// The fields to prime, each with its own primer or the default one.
pub type Primers = Vec<(String, Option<Primer>)>;

/// The identifiers of each class, by their serialized form.
type GroupedIds = Vec<(String, Vec<(String, Value)>)>;

/// The field to prime, where the dots of its name lead to.
struct Target {
    field_name: String,
    class: Arc<ClassMetadata>,
    documents: Vec<Value>,
    mapping: PhpArray,
}

/// `ReferencePrimer`.
#[derive(Debug, Clone)]
pub struct ReferencePrimer {
    dm: Arc<DocumentManager>,
}

fn add_id(grouped: &mut GroupedIds, class_name: &str, id: Value) {
    let index = grouped
        .iter()
        .position(|(name, _)| name == class_name)
        .unwrap_or_else(|| {
            grouped.push((class_name.to_owned(), Vec::new()));
            grouped.len() - 1
        });
    let key = serialize_id(&id);
    let ids = &mut grouped[index].1;
    if !ids.iter().any(|(known, _)| *known == key) {
        ids.push((key, id));
    }
}

impl ReferencePrimer {
    /// `new ReferencePrimer($dm, $uow)`.
    pub const fn new(dm: Arc<DocumentManager>) -> Self {
        Self { dm }
    }

    /// `primeReferences($class, $documents, $fieldName, $hints, $primer)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` and `LogicException` for a field that is
    /// not a reference that can be primed; what the primer throws.
    pub fn prime_references(
        &self,
        class: &Arc<ClassMetadata>,
        documents: &[Value],
        field_name: &str,
        hints: &Hints,
        primer: Option<&Primer>,
    ) -> Result<(), Thrown> {
        let Target {
            field_name,
            class,
            documents,
            mapping,
        } = self.parse_dot_syntax_for_primer(field_name, class.clone(), documents.to_vec())?;
        // Inverse-side references would need to be populated before we can
        // collect references to be primed.
        if !util::isset(&mapping, "reference") || !util::not_empty(&mapping, "isOwningSide") {
            return Err(mongodb_exception::invalid_argument(format!(
                "Field \"{field_name}\" is not the owning side of a reference relationship in class \"{}\"",
                class.name()
            )));
        }
        // Simple references require a target document class so we can
        // construct the priming query.
        if util::string(&mapping, "storeAs").as_deref() == Some(REFERENCE_STORE_AS_ID)
            && !util::not_empty(&mapping, "targetDocument")
        {
            return Err(mongodb_exception::logic(format!(
                "Field \"{field_name}\" is an identifier reference without a target document class in class \"{}\"",
                class.name()
            )));
        }
        let uow = self.dm.get_unit_of_work();
        let r#type = util::string(&mapping, "type").unwrap_or_default();
        let mut grouped_ids = GroupedIds::new();
        for document in &documents {
            let Value::Object(document) = document else {
                continue;
            };
            let value = class.get_field_value(document, &field_name)?;
            // The field will need to be either a Proxy (reference-one) or
            // PersistentCollection (reference-many) in order to prime.
            let Value::Object(object) = &value else {
                continue;
            };
            if r#type == ONE && uow.is_uninitialized_object(&value) {
                let target = self.dm.get_class_metadata(object.class())?;
                add_id(
                    &mut grouped_ids,
                    target.name(),
                    uow.get_document_identifier(object),
                );
            } else if r#type == MANY
                && let Some(collection) = PersistentCollection::of(&value)
            {
                self.add_many_references(collection, &mut grouped_ids)?;
            }
        }
        for (class_name, ids) in grouped_ids {
            let target = self.dm.get_class_metadata(&class_name)?;
            let ids: Vec<Value> = ids.into_iter().map(|(_, id)| id).collect();
            match primer {
                Some(primer) => (primer.0)(&self.dm, &target, &ids, hints)?,
                None => default_primer(&self.dm, &target, &ids, hints)?,
            }
        }
        Ok(())
    }

    /// `parseDotSyntaxForPrimer($fieldName, $class, $documents)`: it goes
    /// through embedded documents to the reference.
    fn parse_dot_syntax_for_primer(
        &self,
        field_name: &str,
        class: Arc<ClassMetadata>,
        documents: Vec<Value>,
    ) -> Result<Target, Thrown> {
        let (first, rest) = match field_name.split_once('.') {
            Some((first, rest)) => (first, Some(rest)),
            None => (field_name, None),
        };
        let Some(mapping) = class.read().field_mapping(first).cloned() else {
            return Err(mongodb_exception::invalid_argument(format!(
                "Field {field_name} cannot be further parsed for priming because it is unmapped."
            )));
        };
        let first = util::string(&mapping, "fieldName").unwrap_or_default();
        if util::isset(&mapping, "reference") {
            if rest.is_some() {
                return Err(mongodb_exception::invalid_argument(format!(
                    "Cannot prime more than one layer deep but field \"{first}\" is a reference and has children in fieldName \"{field_name}\"."
                )));
            }
            return Ok(Target {
                field_name: field_name.to_owned(),
                class,
                documents,
                mapping,
            });
        }
        // Case of embedded document(s) to recurse through:
        if !util::not_empty(&mapping, "embedded") {
            return Err(mongodb_exception::invalid_argument(format!(
                "Field \"{first}\" of fieldName \"{field_name}\" is not an embedded document, therefore no children can be primed. Aborting. This feature does not support traversing nested referenced documents at this time."
            )));
        }
        let Some(target) = util::string(&mapping, "targetDocument") else {
            return Err(mongodb_exception::invalid_argument(format!(
                "No target document class has been specified for this embedded document. However, targetDocument mapping must be specified in order for prime to work on fieldName \"{field_name}\" for mapping of field \"{first}\"."
            )));
        };
        let mut children = Vec::new();
        for document in &documents {
            let Value::Object(document) = document else {
                continue;
            };
            let value = class.get_field_value(document, &first)?;
            match PersistentCollection::of(&value) {
                Some(collection) => children.extend(collection.to_array()?.values().cloned()),
                None => children.push(value),
            }
        }
        let child_class = self.dm.get_class_metadata(&target)?;
        let rest = rest.unwrap_or_default();
        let child_field = rest.split('.').next().unwrap_or_default();
        if child_class.read().field_mapping(child_field).is_none() {
            return Err(mongodb_exception::invalid_argument(format!(
                "Field to prime must exist in embedded target document. Reference fieldName \"{field_name}\" for mapping of target document class \"{target}\"."
            )));
        }
        self.parse_dot_syntax_for_primer(rest, child_class, children)
    }

    /// `addManyReferences($persistentCollection, &$groupedIds)`: the
    /// references of a collection that are not loaded.
    fn add_many_references(
        &self,
        collection: &PersistentCollection,
        grouped_ids: &mut GroupedIds,
    ) -> Result<(), Thrown> {
        let mapping = collection.get_mapping();
        let store_as = util::string(&mapping, "storeAs").unwrap_or_default();
        let uow = self.dm.get_unit_of_work();
        for reference in collection.get_mongo_data().values() {
            let id = get_reference_id(reference, &store_as);
            let class_name = if store_as == REFERENCE_STORE_AS_ID {
                util::string(&mapping, "targetDocument").unwrap_or_default()
            } else {
                self.dm
                    .get_class_name_for_association(&mapping, reference)?
            };
            let class = self.dm.get_class_metadata(&class_name)?;
            let document = uow.try_get_by_id(&id, &class)?;
            if document.is_some_and(|d| !uow.is_uninitialized_object(&Value::Object(d))) {
                continue;
            }
            add_id(
                grouped_ids,
                &class_name,
                class.get_php_identifier_value(&id)?,
            );
        }
        Ok(())
    }
}

/// `defaultPrimer($dm, $class, $ids, $hints)`: one query for the documents.
fn default_primer(
    dm: &Arc<DocumentManager>,
    class: &Arc<ClassMetadata>,
    ids: &[Value],
    hints: &Hints,
) -> Result<(), Thrown> {
    let Some(identifier) = class.identifier() else {
        return Ok(());
    };
    let mut builder = Builder::new(dm, class.name());
    builder
        .field(&identifier)
        .r#in(&PhpArray::list(ids.iter().cloned()));
    let mut query = builder.get_query()?;
    query.set_read_preference(hints.read_preference.clone());
    query.to_array()?;
    Ok(())
}

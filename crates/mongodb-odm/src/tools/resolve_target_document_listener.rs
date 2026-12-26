//! `Doctrine\ODM\MongoDB\Tools\ResolveTargetDocumentListener`.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/ResolveTargetDocumentListener.php

use std::any::Any;
use std::collections::HashMap;
use std::sync::RwLock;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_doctrine_event_manager::{EventArgs, EventListener, EventSubscriber, ListenerError};

use crate::event::{
    LOAD_CLASS_METADATA, LoadClassMetadataEventArgs, ON_CLASS_METADATA_NOT_FOUND,
    OnClassMetadataNotFoundEventArgs,
};
use crate::mapping::class_metadata::{
    ClassMetadata, ClassMetadataInfo, EMBED_MANY, EMBED_ONE, REFERENCE_MANY, REFERENCE_ONE,
};
use crate::poison::IgnorePoison;
use crate::util;

/// `ResolveTargetDocumentListener`: a mechanism to overwrite document
/// interfaces or classes specified as association targets.
#[derive(Debug, Default)]
pub struct ResolveTargetDocumentListener {
    resolve_target_documents: RwLock<HashMap<String, PhpArray>>,
}

/// `getRealClassName($className)`.
fn real_class_name(class_name: &str) -> &str {
    class_name.trim_start_matches('\\')
}

/// `array_replace_recursive($array, $replacements)`.
fn replace_recursive(array: &mut PhpArray, replacements: &PhpArray) {
    for (key, value) in replacements {
        let merged = match (array.get(key), value) {
            (Some(Value::Array(inner)), Value::Array(replacement)) => {
                let mut inner = inner.clone();
                replace_recursive(&mut inner, replacement);
                Value::Array(inner)
            }
            _ => value.clone(),
        };
        array.insert(key.clone(), merged);
    }
}

impl ResolveTargetDocumentListener {
    /// `new ResolveTargetDocumentListener()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `addResolveTargetDocument($originalDocument, $newDocument,
    /// $mapping)`: add a target-document class name to resolve to a new
    /// class name.
    pub fn add_resolve_target_document(
        &self,
        original_document: &str,
        new_document: &str,
        mut mapping: PhpArray,
    ) {
        mapping.insert("targetDocument", Value::from(real_class_name(new_document)));
        self.resolve_target_documents
            .write()
            .ignore_poison()
            .insert(real_class_name(original_document).to_owned(), mapping);
    }

    fn mapping_of(&self, class_name: &str) -> Option<PhpArray> {
        self.resolve_target_documents
            .read()
            .ignore_poison()
            .get(class_name)
            .cloned()
    }

    /// `onClassMetadataNotFound($args)`.
    ///
    /// # Errors
    ///
    /// When the new class has no metadata.
    pub fn on_class_metadata_not_found(
        &self,
        args: &OnClassMetadataNotFoundEventArgs,
    ) -> Result<(), Thrown> {
        let Some(mapping) = self.mapping_of(args.get_class_name()) else {
            return Ok(());
        };
        let target = util::string(&mapping, "targetDocument").unwrap_or_default();
        let metadata = args.get_document_manager().get_class_metadata(&target)?;
        args.set_found_metadata(Some(metadata));
        Ok(())
    }

    /// `loadClassMetadata($args)`: process event and resolve new target
    /// document names.
    ///
    /// # Errors
    ///
    /// When a new mapping is not valid.
    pub fn load_class_metadata(&self, args: &LoadClassMetadataEventArgs) -> Result<(), Thrown> {
        let class: &ClassMetadata = args.get_class_metadata();
        let mappings = class.read().association_mappings.clone();
        for (_, mapping) in &mappings {
            let target = util::string(mapping, "targetDocument").unwrap_or_default();
            if let Some(new_mapping) = self.mapping_of(&target) {
                remap_association(&mut class.write(), mapping, &new_mapping)?;
            }
        }
        Ok(())
    }
}

/// `remapAssociation($classMetadata, $mapping)`.
fn remap_association(
    class: &mut ClassMetadataInfo,
    mapping: &PhpArray,
    replacements: &PhpArray,
) -> Result<(), Thrown> {
    let field_name = util::string(mapping, "fieldName").unwrap_or_default();
    let mut new_mapping = mapping.clone();
    replace_recursive(&mut new_mapping, replacements);
    new_mapping.insert("fieldName", Value::from(field_name.as_str()));

    // clear reference case of duplicate exception
    class.field_mappings.retain(|(name, _)| *name != field_name);
    class
        .association_mappings
        .retain(|(name, _)| *name != field_name);

    match mapping.get(&Key::from("association")) {
        Some(Value::Int(REFERENCE_ONE)) => class.map_one_reference(new_mapping),
        Some(Value::Int(REFERENCE_MANY)) => {
            class.map_many_reference(new_mapping)
        }
        Some(Value::Int(EMBED_ONE)) => class.map_one_embedded(new_mapping),
        Some(Value::Int(EMBED_MANY)) => class.map_many_embedded(new_mapping),
        _ => return Ok(()),
    }
    .map(|_| ())
}

impl EventListener for ResolveTargetDocumentListener {
    fn call(&self, _: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        let args: &dyn Any = event_args;
        if let Some(args) = args.downcast_ref::<OnClassMetadataNotFoundEventArgs>() {
            self.on_class_metadata_not_found(args)?;
        }
        if let Some(args) = args.downcast_ref::<LoadClassMetadataEventArgs>() {
            self.load_class_metadata(args)?;
        }
        Ok(())
    }
}

impl EventSubscriber for ResolveTargetDocumentListener {
    fn get_subscribed_events(&self) -> Vec<String> {
        vec![
            LOAD_CLASS_METADATA.to_owned(),
            ON_CLASS_METADATA_NOT_FOUND.to_owned(),
        ]
    }
}

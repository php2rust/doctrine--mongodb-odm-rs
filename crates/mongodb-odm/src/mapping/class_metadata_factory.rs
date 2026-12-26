//! `Doctrine\ODM\MongoDB\Mapping\ClassMetadataFactory`.
//!
//! It loads class metadata through the configured driver, with inheritance, identifier
//! generators and the `loadClassMetadata` event; persistence's
//! `AbstractClassMetadataFactory` does the caching and the walk up the
//! parent classes.
//!
//! Upstream: doctrine/mongodb-odm src/Mapping/ClassMetadataFactory.php src/Mapping/ClassMetadataFactoryInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "metadata is shared by the factory's cache and its readers"
)]

use std::fmt;
use std::sync::{Arc, RwLock, Weak};

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, numeric, ops};
use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_doctrine_persistence::mapping::{
    AbstractClassMetadataFactory, ClassMetadataFactoryState, ReflectionService,
};
use php2rs_doctrine_persistence::php_reflection::ReflectionClass;

use crate::document_manager::DocumentManager;
use crate::event::{self, LoadClassMetadataEventArgs, OnClassMetadataNotFoundEventArgs};
use crate::id::{
    self, AlnumGenerator, IdGenerator, IncrementGenerator, ObjectIdGenerator, SymfonyUuidGenerator,
    UuidGenerator,
};
use crate::mapping::class_metadata::{
    self, ClassMetadata, ClassMetadataInfo, GENERATOR_TYPE_ALNUM, GENERATOR_TYPE_AUTO,
    GENERATOR_TYPE_CUSTOM, GENERATOR_TYPE_INCREMENT, GENERATOR_TYPE_NONE, GENERATOR_TYPE_UUID,
};
use crate::mapping::mapping_exception;
use crate::poison::IgnorePoison;
use crate::{deprecation, mongodb_exception, types, util};

/// `ClassMetadataFactory`.
pub struct ClassMetadataFactory {
    state: ClassMetadataFactoryState<ClassMetadata>,
    driver: RwLock<Option<Arc<dyn MappingDriver>>>,
    dm: RwLock<Weak<DocumentManager>>,
}

impl fmt::Debug for ClassMetadataFactory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClassMetadataFactory")
            .finish_non_exhaustive()
    }
}

impl Default for ClassMetadataFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl ClassMetadataFactory {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactory";

    /// `new ClassMetadataFactory()`.
    pub fn new() -> Self {
        Self {
            state: ClassMetadataFactoryState::new(),
            driver: RwLock::new(None),
            dm: RwLock::new(Weak::new()),
        }
    }

    /// `setDocumentManager($dm)`.
    pub fn set_document_manager(&self, dm: Weak<DocumentManager>) {
        *self.dm.write().ignore_poison() = dm;
    }

    fn dm(&self) -> Result<Arc<DocumentManager>, Thrown> {
        self.dm.read().ignore_poison().upgrade().ok_or_else(|| {
            Thrown::new(
                "Error",
                "Call to a member function getConfiguration() on null",
                0,
            )
        })
    }

    /// `validateIdentifier($class)`.
    fn validate_identifier(&self, class: &ClassMetadata) -> Result<(), Thrown> {
        let missing = class.read().identifier.is_none();
        if missing && self.is_entity(class) {
            return Err(mapping_exception::identifier_required(class.name()));
        }
        Ok(())
    }
}

/// `completeIdGeneratorMapping($class)`.
fn complete_id_generator_mapping(class: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    let options = class.generator_options.clone();
    match class.generator_type {
        GENERATOR_TYPE_AUTO => {
            let type_name =
                util::string(class.get_identifier_mapping()?, "type").unwrap_or_default();
            match type_name.as_str() {
                "id" | "objectId" => class.id_generator = Some(Arc::new(ObjectIdGenerator)),
                types::UUID => {
                    let field = class.identifier.clone().unwrap_or_default();
                    let Some(uuid_class) = class.property_type_name(&field) else {
                        return Err(mapping_exception::auto_id_generator_needs_type(
                            &class.name,
                            &field,
                        ));
                    };
                    class.id_generator = Some(Arc::new(SymfonyUuidGenerator::new(&uuid_class)?));
                }
                other => {
                    return Err(mapping_exception::unsupported_type_for_auto_generator(
                        &class.name,
                        other,
                    ));
                }
            }
        }
        GENERATOR_TYPE_INCREMENT => {
            let mut generator = IncrementGenerator::default();
            if util::isset(&options, "key") {
                generator.set_key(util::to_string(&util::get(&options, "key"))?.to_string_lossy());
            }
            if util::isset(&options, "collection") {
                generator.set_collection(
                    util::to_string(&util::get(&options, "collection"))?.to_string_lossy(),
                );
            }
            if util::isset(&options, "startingId") {
                generator.set_starting_id(numeric::int_cast(&util::get(&options, "startingId")));
            }
            class.id_generator = Some(Arc::new(generator));
        }
        GENERATOR_TYPE_UUID => {
            let mut generator = UuidGenerator::default();
            if util::isset(&options, "salt") {
                generator.set_salt(util::lossy(&util::get(&options, "salt"))?);
            }
            class.id_generator = Some(Arc::new(generator));
        }
        GENERATOR_TYPE_ALNUM => {
            let mut generator = AlnumGenerator::default();
            if util::isset(&options, "pad") {
                generator.set_pad(ops::to_int(&util::get(&options, "pad")));
            }
            if util::isset(&options, "chars") {
                generator.set_chars(util::lossy(&util::get(&options, "chars"))?);
            } else if util::isset(&options, "awkwardSafe") {
                generator.set_awkward_safe_mode(util::get(&options, "awkwardSafe").is_truthy());
            }
            class.id_generator = Some(Arc::new(generator));
        }
        GENERATOR_TYPE_CUSTOM => {
            class.id_generator = Some(custom_generator(&class.name, options)?);
        }
        GENERATOR_TYPE_NONE => {}
        other => {
            return Err(Thrown::new(
                mongodb_exception::MAPPING_EXCEPTION,
                format!("Unknown generator type: {other}"),
                0,
            ));
        }
    }
    Ok(())
}

/// The generator of the class in the option `class`, with the other
/// options set.
fn custom_generator(
    class_name: &str,
    mut options: PhpArray,
) -> Result<Arc<dyn IdGenerator>, Thrown> {
    if !util::not_empty(&options, "class") {
        return Err(mapping_exception::missing_id_generator_class(class_name));
    }
    let generator_class = util::lossy(&util::get(&options, "class"))?;
    options.remove(&Key::from("class"));
    let Some(mut generator) = id::new_generator(&generator_class) else {
        // Its name as the class declares it.
        let reflection = ReflectionClass::new(&generator_class).map_err(|_| {
            Thrown::new("Error", format!("Class \"{generator_class}\" not found"), 0)
        })?;
        return Err(mapping_exception::class_is_not_a_valid_generator(
            reflection.get_name(),
        ));
    };
    for (name, value) in options.iter() {
        let name = util::key_string(name);
        if !generator.set_option(&name, value)? {
            return Err(mapping_exception::missing_generator_setter(
                generator.class(),
                &name,
            ));
        }
    }
    Ok(Arc::from(generator))
}

impl AbstractClassMetadataFactory for ClassMetadataFactory {
    type Metadata = ClassMetadata;

    fn factory_state(&self) -> &ClassMetadataFactoryState<ClassMetadata> {
        &self.state
    }

    fn initialize(&self) -> Result<(), Thrown> {
        mongodb_exception::register_classes();
        let driver = self
            .dm()?
            .get_configuration()
            .get_metadata_driver_impl()
            .ok_or_else(mongodb_exception::no_metadata_driver_configured)?;
        *self.driver.write().ignore_poison() = Some(driver);
        self.state.set_initialized(true);
        Ok(())
    }

    fn get_driver(&self) -> Result<Arc<dyn MappingDriver>, Thrown> {
        self.driver
            .read()
            .ignore_poison()
            .clone()
            .ok_or_else(mongodb_exception::no_metadata_driver_configured)
    }

    fn wakeup_reflection(
        &self,
        _class: &Arc<ClassMetadata>,
        _refl_service: &dyn ReflectionService,
    ) -> Result<(), Thrown> {
        Ok(())
    }

    fn initialize_reflection(
        &self,
        _class: &Arc<ClassMetadata>,
        _refl_service: &dyn ReflectionService,
    ) -> Result<(), Thrown> {
        Ok(())
    }

    fn is_entity(&self, class: &ClassMetadata) -> bool {
        let info = class.read();
        !info.is_mapped_superclass
            && !info.is_embedded_document
            && !info.is_query_result_document
            && !info.is_view
    }

    #[expect(clippy::too_many_lines, reason = "upstream's method, step by step")]
    fn do_load_metadata(
        &self,
        class: &Arc<ClassMetadata>,
        parent: Option<&Arc<ClassMetadata>>,
        root_entity_found: bool,
        non_superclass_parents: &[String],
    ) -> Result<(), Thrown> {
        if let Some(parent) = parent {
            let parent = parent.read().clone();
            let mut info = class.write();
            info.inheritance_type = parent.inheritance_type;
            info.set_discriminator_field(parent.discriminator_field.as_deref())?;
            info.set_discriminator_map(&parent.discriminator_map)?;
            info.set_default_discriminator_value(parent.default_discriminator_value.as_deref())?;
            info.generator_type = parent.generator_type;
            // addInheritedFields()
            for (_, mapping) in &parent.field_mappings {
                let mut mapping = mapping.clone();
                if !util::isset(&mapping, "inherited") && !parent.is_mapped_superclass {
                    mapping.insert("inherited", Value::from(parent.name.as_str()));
                }
                if !util::isset(&mapping, "declared") {
                    mapping.insert("declared", Value::from(parent.name.as_str()));
                }
                info.add_inherited_field_mapping(mapping);
            }
            for (name, accessor) in &parent.property_accessors {
                info.property_accessors
                    .insert(name.clone(), accessor.clone());
            }
            // addInheritedRelations()
            for (_, mapping) in &parent.association_mappings {
                let mut mapping = mapping.clone();
                if parent.is_mapped_superclass {
                    mapping.insert("sourceDocument", Value::from(info.name.as_str()));
                }
                if !util::isset(&mapping, "inherited") && !parent.is_mapped_superclass {
                    mapping.insert("inherited", Value::from(parent.name.as_str()));
                }
                if !util::isset(&mapping, "declared") {
                    mapping.insert("declared", Value::from(parent.name.as_str()));
                }
                info.add_inherited_association_mapping(mapping);
            }
            // addInheritedIndexes()
            for index in &parent.indexes {
                info.add_index(&util::array(index, "keys"), util::array(index, "options"));
            }
            // setInheritedShardKey()
            if parent.is_sharded() {
                info.set_shard_key(
                    &util::array(&parent.shard_key, "keys"),
                    util::array(&parent.shard_key, "options"),
                )?;
            }
            info.identifier.clone_from(&parent.identifier);
            info.is_versioned = parent.is_versioned;
            info.version_field.clone_from(&parent.version_field);
            info.lifecycle_callbacks
                .clone_from(&parent.lifecycle_callbacks);
            info.also_load_methods.clone_from(&parent.also_load_methods);
            info.change_tracking_policy = parent.change_tracking_policy;
            info.read_preference.clone_from(&parent.read_preference);
            info.read_preference_tags = parent.read_preference_tags.clone();
            info.write_concern = parent.write_concern.clone();
            if parent.is_mapped_superclass {
                info.set_custom_repository_class(parent.custom_repository_class_name.as_deref());
            }
            if parent.is_file {
                info.is_file = true;
                info.set_bucket_name(parent.bucket_name.as_deref().unwrap_or_default());
                if parent.chunk_size_bytes.is_some() {
                    info.chunk_size_bytes = parent.chunk_size_bytes;
                }
            }
        }

        self.get_driver()?
            .load_metadata_for_class(class.name(), &**class)?;

        self.validate_identifier(class)?;

        let parent_info = parent.map(|p| p.read().clone());
        {
            let mut info = class.write();
            match &parent_info {
                Some(parent)
                    if root_entity_found && parent.generator_type == info.generator_type =>
                {
                    if parent.generator_type != 0 {
                        info.generator_type = parent.generator_type;
                    }
                    if !parent.generator_options.is_empty() {
                        info.generator_options = parent.generator_options.clone();
                    }
                    if parent.id_generator.is_some() {
                        info.id_generator.clone_from(&parent.id_generator);
                    }
                }
                _ => {
                    if info.identifier.is_some() {
                        complete_id_generator_mapping(&mut info)?;
                    }
                }
            }
            if let Some(parent) = &parent_info
                && parent.is_inheritance_type_single_collection()
            {
                info.db.clone_from(&parent.db);
                info.collection.clone_from(&parent.collection);
            }
            info.set_parent_classes(non_superclass_parents);
        }

        let dm = self.dm()?;
        let args = LoadClassMetadataEventArgs::new(class.clone(), dm.clone());
        dm.get_event_manager()
            .dispatch_event(event::LOAD_CLASS_METADATA, Some(&args))
            .map_err(event::listener_error)?;
        let (notify, inheritance_type) = {
            let info = class.read();
            (info.is_change_tracking_notify(), info.inheritance_type)
        };
        let name = class.name();
        if notify {
            deprecation::trigger(
                "2.4",
                &format!(
                    "NOTIFY tracking policy used in class \"{name}\" is deprecated. Please use DEFERRED_EXPLICIT instead."
                ),
            )?;
        }
        if inheritance_type == class_metadata::INHERITANCE_TYPE_COLLECTION_PER_CLASS {
            deprecation::trigger(
                "2.17",
                &format!(
                    "COLLECTION_PER_CLASS inheritance type used in class \"{name}\" is deprecated with no replacement. Remove the InheritanceType attribute/annotation: each class is already mapped to its own collection."
                ),
            )?;
        }
        Ok(())
    }

    fn new_class_metadata_instance(&self, class_name: &str) -> Result<Arc<ClassMetadata>, Thrown> {
        Ok(Arc::new(ClassMetadata::new(class_name)?))
    }

    fn on_not_found_metadata(
        &self,
        class_name: &str,
    ) -> Result<Option<Arc<ClassMetadata>>, Thrown> {
        let dm = self.dm()?;
        let evm = dm.get_event_manager();
        if !evm.has_listeners(event::ON_CLASS_METADATA_NOT_FOUND) {
            return Ok(None);
        }
        let args = OnClassMetadataNotFoundEventArgs::new(class_name, dm);
        evm.dispatch_event(event::ON_CLASS_METADATA_NOT_FOUND, Some(&args))
            .map_err(event::listener_error)?;
        Ok(args.get_found_metadata())
    }
}

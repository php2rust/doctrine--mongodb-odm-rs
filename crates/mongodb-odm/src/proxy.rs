//! The proxy factory: `getReference()`'s documents, loaded on first use.
//!
//! They are PHP 8.4's native lazy ghosts ([`DocumentObject`]), whatever the
//! configuration says: the port has neither the `LazyGhost` nor the
//! `ProxyManager` proxies. A class whose instances are another Rust type has
//! no ghosts; its reference is loaded at once, and is an instance with
//! only its identifier when the document is missing.
//!
//! Upstream: doctrine/mongodb-odm src/Proxy/Factory/ProxyFactory.php src/Proxy/Factory/NativeLazyObjectFactory.php src/Utility/LifecycleEventManager.php

#![expect(
    clippy::disallowed_types,
    reason = "class metadata and the document manager are shared"
)]

use std::sync::{Arc, Mutex, Weak};

use php_value::{Object, PhpArray, PhpObject, Thrown, Value};
use php2rust_doctrine_persistence::php_reflection::{PropertyAccessor as _, ReflectionProperty};

use crate::document_manager::DocumentManager;
use crate::event::{self, DocumentNotFoundEventArgs};
use crate::mapping::class_metadata::ClassMetadata;
use crate::mapping::property_accessors::property_key;
use crate::mongodb_exception;
use crate::object::DocumentObject;
use crate::poison::IgnorePoison;
use crate::unit_of_work::Hints;

/// `NativeLazyObjectFactory::$lazyObjects`: the ghosts made while tracking
/// is enabled.
static LAZY_OBJECTS: Mutex<Option<Vec<Weak<dyn PhpObject>>>> = Mutex::new(None);

/// `NativeLazyObjectFactory`.
#[derive(Debug, Clone)]
pub struct ProxyFactory {
    dm: Weak<DocumentManager>,
}

impl ProxyFactory {
    /// `new NativeLazyObjectFactory($documentManager)`.
    pub const fn new(dm: Weak<DocumentManager>) -> Self {
        Self { dm }
    }

    /// `generateProxyClasses($classes)`: there is nothing to generate, so
    /// only their number.
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub const fn generate_proxy_classes(&self, classes: &[Arc<ClassMetadata>]) -> usize {
        classes.len()
    }

    /// `getProxy($metadata, $identifier)`: an uninitialized lazy ghost with
    /// its identifier and its unmapped properties set. Initializing it loads
    /// the document, or throws `DocumentNotFoundException` unless a
    /// `documentNotFound` listener disables that.
    ///
    /// # Errors
    ///
    /// For a class that is not declared.
    pub fn get_proxy(
        &self,
        metadata: &Arc<ClassMetadata>,
        identifier: &Value,
    ) -> Result<Object, Thrown> {
        let document = metadata.new_instance()?;
        let Some(ghost) = DocumentObject::of(&*document) else {
            return self.load_now(metadata, identifier, document);
        };
        let identifier_field = metadata.identifier().unwrap_or_default();
        let identifier_accessor = metadata.read().accessor(&identifier_field)?;
        let dm = self.dm.clone();
        let class_name = metadata.name().to_owned();
        let id = identifier.clone();
        ghost.reset_as_lazy_ghost(move |object| {
            let dm = dm
                .upgrade()
                .ok_or_else(mongodb_exception::document_manager_closed)?;
            load(&dm, &class_name, &id, object)
        })?;
        let identifier_key = property_key(identifier_accessor.reflection(), ghost);
        ghost.set(&identifier_key, identifier.clone());
        for name in ghost.property_names() {
            // A private property of a parent class is not among the class's
            // `getProperties()`: it stays lazy.
            let visible = ReflectionProperty::new(metadata.name(), &name).is_ok();
            if visible && !metadata.read().property_accessors.contains_key(&name) {
                ghost.skip_lazy_property(&name);
            }
        }
        if let Some(objects) = &mut *LAZY_OBJECTS.lock().ignore_poison() {
            objects.retain(|object| object.strong_count() > 0);
            objects.push(Arc::downgrade(&document));
        }
        Ok(document)
    }

    fn load_now(
        &self,
        metadata: &Arc<ClassMetadata>,
        identifier: &Value,
        document: Object,
    ) -> Result<Object, Thrown> {
        let dm = self
            .dm
            .upgrade()
            .ok_or_else(mongodb_exception::document_manager_closed)?;
        metadata.set_identifier_value(&document, identifier)?;
        dm.get_unit_of_work()
            .get_document_persister(metadata.name())?
            .load(
                &identifier_criteria(metadata, identifier),
                Some(document.clone()),
                Hints::default(),
                None,
            )?;
        Ok(document)
    }

    /// `NativeLazyObjectFactory::enableTracking($enabled)`, for tests.
    pub fn enable_tracking(enabled: bool) {
        let mut objects = LAZY_OBJECTS.lock().ignore_poison();
        if !enabled {
            *objects = None;
        } else if objects.is_none() {
            *objects = Some(Vec::new());
        }
    }

    /// `NativeLazyObjectFactory::isLazyObject($object)`, for tests: whether
    /// [`Self::get_proxy`] made the object, loaded since or not.
    ///
    /// # Errors
    ///
    /// `LogicException` while tracking is not enabled.
    pub fn is_lazy_object(object: &Object) -> Result<bool, Thrown> {
        LAZY_OBJECTS.lock().ignore_poison().as_ref().map_or_else(
            || {
                Err(mongodb_exception::logic(
                    "Lazy object tracking is not enabled.",
                ))
            },
            |objects| {
                Ok(objects
                    .iter()
                    .filter_map(Weak::upgrade)
                    .any(|known| Arc::ptr_eq(&known, object)))
            },
        )
    }
}

/// `[$metadata->identifier => $identifier]`.
fn identifier_criteria(metadata: &ClassMetadata, identifier: &Value) -> Value {
    let mut criteria = PhpArray::new();
    criteria.insert(
        metadata.identifier().unwrap_or_default(),
        identifier.clone(),
    );
    Value::Array(criteria)
}

/// A proxy's initializer.
fn load(
    dm: &Arc<DocumentManager>,
    class_name: &str,
    identifier: &Value,
    object: &Object,
) -> Result<(), Thrown> {
    let metadata = dm.get_class_metadata(class_name)?;
    let original = dm
        .get_unit_of_work()
        .get_document_persister(class_name)?
        .load(
            &identifier_criteria(&metadata, identifier),
            Some(object.clone()),
            Hints::default(),
            None,
        )?;
    if original.is_some() {
        return Ok(());
    }
    let args = DocumentNotFoundEventArgs::new(object.clone(), dm.clone(), identifier.clone());
    dm.get_event_manager()
        .dispatch_event(event::DOCUMENT_NOT_FOUND, Some(&args))
        .map_err(event::listener_error)?;
    if args.is_exception_disabled() {
        return Ok(());
    }
    Err(mongodb_exception::document_not_found(
        class_name, identifier,
    ))
}

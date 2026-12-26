//! The ODM's events (`Doctrine\ODM\MongoDB\Events`) and their arguments
//! (`Doctrine\ODM\MongoDB\Event\*`).
//!
//! Event arguments are Rust values passed to listeners as
//! `&dyn EventArgs`; a listener downcasts them (`(args as &dyn
//! Any).downcast_ref::<LifecycleEventArgs>()`).
//!
//! Upstream: doctrine/mongodb-odm src/Events.php src/Event/LifecycleEventArgs.php src/Event/PreUpdateEventArgs.php src/Event/LoadClassMetadataEventArgs.php src/Event/ManagerEventArgs.php src/Event/PreFlushEventArgs.php src/Event/OnFlushEventArgs.php src/Event/PostFlushEventArgs.php src/Event/OnClearEventArgs.php src/Event/PreLoadEventArgs.php src/Event/PostCollectionLoadEventArgs.php src/Event/DocumentNotFoundEventArgs.php src/Event/OnClassMetadataNotFoundEventArgs.php

#![expect(
    clippy::disallowed_types,
    reason = "event arguments hold the document manager and metadata listeners keep"
)]

use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::Session;

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::ClassMetadata;
use crate::persistent_collection::PersistentCollection;
use crate::poison::IgnorePoison;
use crate::{mongodb_exception, util};

/// `Events::preRemove`.
pub const PRE_REMOVE: &str = "preRemove";
/// `Events::postRemove`.
pub const POST_REMOVE: &str = "postRemove";
/// `Events::prePersist`.
pub const PRE_PERSIST: &str = "prePersist";
/// `Events::postPersist`.
pub const POST_PERSIST: &str = "postPersist";
/// `Events::preUpdate`.
pub const PRE_UPDATE: &str = "preUpdate";
/// `Events::postUpdate`.
pub const POST_UPDATE: &str = "postUpdate";
/// `Events::preLoad`.
pub const PRE_LOAD: &str = "preLoad";
/// `Events::postLoad`.
pub const POST_LOAD: &str = "postLoad";
/// `Events::loadClassMetadata`.
pub const LOAD_CLASS_METADATA: &str = "loadClassMetadata";
/// `Events::onClassMetadataNotFound`.
pub const ON_CLASS_METADATA_NOT_FOUND: &str = "onClassMetadataNotFound";
/// `Events::preFlush`.
pub const PRE_FLUSH: &str = "preFlush";
/// `Events::onFlush`.
pub const ON_FLUSH: &str = "onFlush";
/// `Events::postFlush`.
pub const POST_FLUSH: &str = "postFlush";
/// `Events::onClear`.
pub const ON_CLEAR: &str = "onClear";
/// `Events::documentNotFound`.
pub const DOCUMENT_NOT_FOUND: &str = "documentNotFound";
/// `Events::postCollectionLoad`.
pub const POST_COLLECTION_LOAD: &str = "postCollectionLoad";

/// `LifecycleEventArgs`: the document and the document manager.
#[derive(Clone)]
pub struct LifecycleEventArgs {
    document: Object,
    dm: Arc<DocumentManager>,
    session: Option<Object>,
}

impl fmt::Debug for LifecycleEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LifecycleEventArgs")
            .field("document", &self.document.class())
            .finish_non_exhaustive()
    }
}

impl LifecycleEventArgs {
    /// `new LifecycleEventArgs($document, $dm)`.
    pub const fn new(document: Object, dm: Arc<DocumentManager>) -> Self {
        Self {
            document,
            dm,
            session: None,
        }
    }

    /// The arguments of an event of a transactional flush (`$session`).
    #[must_use]
    pub fn with_session(mut self, session: Option<Object>) -> Self {
        self.session = session;
        self
    }

    /// `$session`: of the transaction in progress.
    pub fn session(&self) -> Option<&Session> {
        self.session
            .as_ref()
            .and_then(|session| session.downcast_ref::<Session>())
    }

    /// `isInTransaction()`.
    pub fn is_in_transaction(&self) -> bool {
        self.session().is_some_and(Session::is_in_transaction)
    }

    /// `getDocument()`.
    pub const fn get_document(&self) -> &Object {
        &self.document
    }

    /// `getObject()`.
    pub const fn get_object(&self) -> &Object {
        &self.document
    }

    /// `getDocumentManager()`.
    pub const fn get_document_manager(&self) -> &Arc<DocumentManager> {
        &self.dm
    }
}

impl EventArgs for LifecycleEventArgs {}

/// `PreUpdateEventArgs`: a lifecycle event with the document's change set.
#[derive(Clone)]
pub struct PreUpdateEventArgs {
    base: LifecycleEventArgs,
    change_set: Arc<Mutex<PhpArray>>,
}

impl fmt::Debug for PreUpdateEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreUpdateEventArgs")
            .field("base", &self.base)
            .field("change_set", &self.change_set)
            .finish()
    }
}

impl PreUpdateEventArgs {
    /// `new PreUpdateEventArgs($document, $dm, $changeSet)`.
    pub fn new(document: Object, dm: Arc<DocumentManager>, change_set: PhpArray) -> Self {
        Self {
            base: LifecycleEventArgs::new(document, dm),
            change_set: Arc::new(Mutex::new(change_set)),
        }
    }

    /// The arguments of an event of a transactional flush (`$session`).
    #[must_use]
    pub fn with_session(mut self, session: Option<Object>) -> Self {
        self.base = self.base.with_session(session);
        self
    }

    /// The `LifecycleEventArgs` part.
    pub const fn lifecycle(&self) -> &LifecycleEventArgs {
        &self.base
    }

    /// `getDocument()`.
    pub const fn get_document(&self) -> &Object {
        self.base.get_document()
    }

    /// `getDocumentManager()`.
    pub const fn get_document_manager(&self) -> &Arc<DocumentManager> {
        self.base.get_document_manager()
    }

    /// `getDocumentChangeSet()`.
    pub fn get_document_change_set(&self) -> PhpArray {
        self.change_set.lock().ignore_poison().clone()
    }

    /// `hasChangedField($field)`.
    pub fn has_changed_field(&self, field: &str) -> bool {
        util::isset(&self.change_set.lock().ignore_poison(), field)
    }

    fn pair(&self, field: &str) -> Result<PhpArray, Thrown> {
        let pair = util::get(&self.change_set.lock().ignore_poison(), field);
        match pair {
            Value::Array(pair) => Ok(pair),
            _ => Err(mongodb_exception::invalid_argument(format!(
                "Field \"{field}\" is not a valid field of the document \"{}\" in PreUpdateEventArgs.",
                self.get_document().class()
            ))),
        }
    }

    /// `getOldValue($field)`.
    pub fn get_old_value(&self, field: &str) -> Result<Value, Thrown> {
        Ok(self
            .pair(field)?
            .values()
            .next()
            .cloned()
            .unwrap_or_default())
    }

    /// `getNewValue($field)`.
    pub fn get_new_value(&self, field: &str) -> Result<Value, Thrown> {
        Ok(self
            .pair(field)?
            .values()
            .nth(1)
            .cloned()
            .unwrap_or_default())
    }

    /// `setNewValue($field, $value)`: also the unit of work's change set.
    pub fn set_new_value(&self, field: &str, value: Value) -> Result<(), Thrown> {
        let mut pair = self.pair(field)?;
        pair.insert(1_i64, value);
        let change_set = {
            let mut change_set = self.change_set.lock().ignore_poison();
            change_set.insert(field, Value::Array(pair));
            change_set.clone()
        };
        self.get_document_manager()
            .get_unit_of_work()
            .set_document_change_set(self.get_document(), change_set);
        Ok(())
    }
}

impl EventArgs for PreUpdateEventArgs {}

/// `PreLoadEventArgs`: a lifecycle event with the document's data, which
/// listeners may change before hydration.
#[derive(Clone)]
pub struct PreLoadEventArgs {
    base: LifecycleEventArgs,
    data: Arc<Mutex<PhpArray>>,
}

impl fmt::Debug for PreLoadEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreLoadEventArgs")
            .field("base", &self.base)
            .finish_non_exhaustive()
    }
}

impl PreLoadEventArgs {
    /// `new PreLoadEventArgs($document, $dm, $data)`.
    pub fn new(document: Object, dm: Arc<DocumentManager>, data: PhpArray) -> Self {
        Self {
            base: LifecycleEventArgs::new(document, dm),
            data: Arc::new(Mutex::new(data)),
        }
    }

    /// The `LifecycleEventArgs` part.
    pub const fn lifecycle(&self) -> &LifecycleEventArgs {
        &self.base
    }

    /// `getData()`.
    pub fn get_data(&self) -> PhpArray {
        self.data.lock().ignore_poison().clone()
    }

    /// `$args->getData()` by reference: changes the data.
    pub fn set_data(&self, data: PhpArray) {
        *self.data.lock().ignore_poison() = data;
    }
}

impl EventArgs for PreLoadEventArgs {}

/// `ManagerEventArgs` and its subclasses (`PreFlushEventArgs`,
/// `OnFlushEventArgs`, `PostFlushEventArgs`): the document manager.
#[derive(Clone)]
pub struct ManagerEventArgs {
    dm: Arc<DocumentManager>,
}

impl fmt::Debug for ManagerEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ManagerEventArgs").finish_non_exhaustive()
    }
}

impl ManagerEventArgs {
    /// `new ManagerEventArgs($dm)`.
    pub const fn new(dm: Arc<DocumentManager>) -> Self {
        Self { dm }
    }

    /// `getDocumentManager()`.
    pub const fn get_document_manager(&self) -> &Arc<DocumentManager> {
        &self.dm
    }
}

impl EventArgs for ManagerEventArgs {}

/// `PostCollectionLoadEventArgs`: the collection that was loaded.
#[derive(Clone)]
pub struct PostCollectionLoadEventArgs {
    collection: Object,
    base: ManagerEventArgs,
}

impl fmt::Debug for PostCollectionLoadEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PostCollectionLoadEventArgs")
            .field("collection", &self.collection.class())
            .finish_non_exhaustive()
    }
}

impl PostCollectionLoadEventArgs {
    /// `getCollection()`, as the PHP object.
    pub const fn get_collection_object(&self) -> &Object {
        &self.collection
    }

    /// `new PostCollectionLoadEventArgs($collection, $dm)`.
    pub fn new(collection: Object, dm: Arc<DocumentManager>) -> Self {
        Self {
            collection,
            base: ManagerEventArgs::new(dm),
        }
    }

    /// `getCollection()`.
    pub fn get_collection(&self) -> Option<&PersistentCollection> {
        PersistentCollection::from_object(&self.collection)
    }

    /// `getDocumentManager()`.
    pub const fn get_document_manager(&self) -> &Arc<DocumentManager> {
        self.base.get_document_manager()
    }
}

impl EventArgs for PostCollectionLoadEventArgs {}

/// `OnClearEventArgs`: the document manager and the class cleared (always
/// `null` since 2.0: `clear()` clears everything).
#[derive(Clone)]
pub struct OnClearEventArgs {
    dm: Arc<DocumentManager>,
    document_class: Option<String>,
}

impl fmt::Debug for OnClearEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OnClearEventArgs")
            .field("document_class", &self.document_class)
            .finish_non_exhaustive()
    }
}

impl OnClearEventArgs {
    /// `new OnClearEventArgs($dm, $documentClass)`.
    pub const fn new(dm: Arc<DocumentManager>, document_class: Option<String>) -> Self {
        Self { dm, document_class }
    }

    /// `getDocumentManager()`.
    pub const fn get_document_manager(&self) -> &Arc<DocumentManager> {
        &self.dm
    }

    /// `getDocumentClass()`.
    pub fn get_document_class(&self) -> Option<&str> {
        self.document_class.as_deref()
    }

    /// `clearsAllDocuments()`.
    pub const fn clears_all_documents(&self) -> bool {
        self.document_class.is_none()
    }
}

impl EventArgs for OnClearEventArgs {}

/// `LoadClassMetadataEventArgs`: the metadata just loaded.
#[derive(Clone)]
pub struct LoadClassMetadataEventArgs {
    metadata: Arc<ClassMetadata>,
    dm: Arc<DocumentManager>,
}

impl fmt::Debug for LoadClassMetadataEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadClassMetadataEventArgs")
            .field("metadata", &self.metadata.name())
            .finish_non_exhaustive()
    }
}

impl LoadClassMetadataEventArgs {
    /// `new LoadClassMetadataEventArgs($classMetadata, $dm)`.
    pub const fn new(metadata: Arc<ClassMetadata>, dm: Arc<DocumentManager>) -> Self {
        Self { metadata, dm }
    }

    /// `getClassMetadata()`.
    pub const fn get_class_metadata(&self) -> &Arc<ClassMetadata> {
        &self.metadata
    }

    /// `getDocumentManager()`.
    pub const fn get_document_manager(&self) -> &Arc<DocumentManager> {
        &self.dm
    }
}

impl EventArgs for LoadClassMetadataEventArgs {}

/// `DocumentNotFoundEventArgs`: a reference whose document is missing;
/// a listener may disable the exception.
#[derive(Clone)]
pub struct DocumentNotFoundEventArgs {
    base: LifecycleEventArgs,
    identifier: Value,
    disable_exception: Arc<Mutex<bool>>,
}

impl fmt::Debug for DocumentNotFoundEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentNotFoundEventArgs")
            .field("identifier", &self.identifier)
            .finish_non_exhaustive()
    }
}

impl DocumentNotFoundEventArgs {
    /// `new DocumentNotFoundEventArgs($document, $dm, $identifier)`.
    pub fn new(document: Object, dm: Arc<DocumentManager>, identifier: Value) -> Self {
        Self {
            base: LifecycleEventArgs::new(document, dm),
            identifier,
            disable_exception: Arc::new(Mutex::new(false)),
        }
    }

    /// The `LifecycleEventArgs` part.
    pub const fn lifecycle(&self) -> &LifecycleEventArgs {
        &self.base
    }

    /// `getIdentifier()`.
    pub const fn get_identifier(&self) -> &Value {
        &self.identifier
    }

    /// `isExceptionDisabled()`.
    pub fn is_exception_disabled(&self) -> bool {
        *self.disable_exception.lock().ignore_poison()
    }

    /// `disableException($disableException)`.
    pub fn disable_exception(&self, disable: bool) {
        *self.disable_exception.lock().ignore_poison() = disable;
    }
}

impl EventArgs for DocumentNotFoundEventArgs {}

/// `OnClassMetadataNotFoundEventArgs`: a class without metadata; a
/// listener may provide it.
#[derive(Clone)]
pub struct OnClassMetadataNotFoundEventArgs {
    class_name: String,
    dm: Arc<DocumentManager>,
    found_metadata: Arc<Mutex<Option<Arc<ClassMetadata>>>>,
}

impl fmt::Debug for OnClassMetadataNotFoundEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OnClassMetadataNotFoundEventArgs")
            .field("class_name", &self.class_name)
            .finish_non_exhaustive()
    }
}

impl OnClassMetadataNotFoundEventArgs {
    /// `new OnClassMetadataNotFoundEventArgs($className, $dm)`.
    pub fn new(class_name: &str, dm: Arc<DocumentManager>) -> Self {
        Self {
            class_name: class_name.to_owned(),
            dm,
            found_metadata: Arc::new(Mutex::new(None)),
        }
    }

    /// `getClassName()`.
    pub fn get_class_name(&self) -> &str {
        &self.class_name
    }

    /// `getDocumentManager()`.
    pub const fn get_document_manager(&self) -> &Arc<DocumentManager> {
        &self.dm
    }

    /// `setFoundMetadata($classMetadata)`.
    pub fn set_found_metadata(&self, metadata: Option<Arc<ClassMetadata>>) {
        *self.found_metadata.lock().ignore_poison() = metadata;
    }

    /// `getFoundMetadata()`.
    pub fn get_found_metadata(&self) -> Option<Arc<ClassMetadata>> {
        self.found_metadata.lock().ignore_poison().clone()
    }
}

impl EventArgs for OnClassMetadataNotFoundEventArgs {}

/// A listener's error as a `Thrown`: the `Thrown` it raised, or an
/// `Exception` with its message.
pub fn listener_error(error: php2rs_doctrine_event_manager::ListenerError) -> Thrown {
    match error.downcast::<Thrown>() {
        Ok(thrown) => *thrown,
        Err(other) => Thrown::new("Exception", other.to_string(), 0),
    }
}

//! `Utility\LifecycleEventManager`: it calls the lifecycle callbacks of the
//! documents and tells the listeners.
//!
//! In a transactional flush each event of a document is sent one time, also
//! when the transaction is tried again.
//!
//! Upstream: doctrine/mongodb-odm src/Utility/LifecycleEventManager.php

#![expect(
    clippy::disallowed_types,
    reason = "documents are PHP objects (shared handles) and metadata is shared with the factory"
)]

use std::collections::HashSet;
use std::fmt;
use std::sync::{Arc, Mutex, Weak};

use php2rs_compatibility_tools::value::{Object, Thrown, Value};
use php2rs_doctrine_event_manager::EventArgs;

use crate::document_manager::DocumentManager;
use crate::event::{
    self, DocumentNotFoundEventArgs, LifecycleEventArgs, PostCollectionLoadEventArgs,
    PreUpdateEventArgs,
};
use crate::mapping::class_metadata::{ClassMetadata, ONE};
use crate::poison::IgnorePoison;
use crate::{mongodb_exception, persistent_collection, util};

#[derive(Default)]
struct State {
    /// The session of the transactional flush in progress.
    session: Option<Object>,
    /// `$transactionalEvents`: the documents and the names of the events.
    sent: HashSet<(usize, &'static str)>,
}

/// `LifecycleEventManager`.
pub struct LifecycleEventManager {
    dm: Weak<DocumentManager>,
    state: Mutex<State>,
}

impl fmt::Debug for LifecycleEventManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LifecycleEventManager")
            .finish_non_exhaustive()
    }
}

/// The embedded documents that a document holds, one or many for each field.
fn embedded_documents(class: &ClassMetadata, document: &Object) -> Result<Vec<Object>, Thrown> {
    let mut documents = Vec::new();
    for (field, mapping) in class.association_mappings() {
        if !util::isset(&mapping, "embedded") {
            continue;
        }
        let value = class.accessor_value(document, &field)?;
        if util::string(&mapping, "type").as_deref() == Some(ONE) {
            documents.extend(value.as_object().cloned());
        } else {
            documents.extend(
                persistent_collection::elements_of(&value)?
                    .values()
                    .filter_map(Value::as_object)
                    .cloned(),
            );
        }
    }
    Ok(documents)
}

impl LifecycleEventManager {
    /// `new LifecycleEventManager($dm, $uow, $evm)`.
    pub fn new(dm: Weak<DocumentManager>) -> Self {
        Self {
            dm,
            state: Mutex::default(),
        }
    }

    fn dm(&self) -> Result<Arc<DocumentManager>, Thrown> {
        self.dm
            .upgrade()
            .ok_or_else(mongodb_exception::document_manager_closed)
    }

    /// `clearTransactionalState()`.
    pub fn clear_transactional_state(&self) {
        *self.state.lock().ignore_poison() = State::default();
    }

    /// `enableTransactionalMode($session)`.
    pub fn enable_transactional_mode(&self, session: &Object) {
        self.state.lock().ignore_poison().session = Some(session.clone());
    }

    /// `documentNotFound($proxy, $id)`: whether a listener disabled the
    /// exception.
    ///
    /// # Errors
    ///
    /// What a listener throws.
    pub fn document_not_found(&self, proxy: &Object, id: &Value) -> Result<bool, Thrown> {
        let args = DocumentNotFoundEventArgs::new(proxy.clone(), self.dm()?, id.clone());
        self.send(event::DOCUMENT_NOT_FOUND, &args)?;
        Ok(args.is_exception_disabled())
    }

    /// `postCollectionLoad($coll)`.
    ///
    /// # Errors
    ///
    /// What a listener throws.
    pub fn post_collection_load(&self, collection: &Object) -> Result<(), Thrown> {
        let args = PostCollectionLoadEventArgs::new(collection.clone(), self.dm()?);
        self.send(event::POST_COLLECTION_LOAD, &args)
    }

    /// `postPersist($class, $document, $session)`, and of the embedded
    /// documents.
    ///
    /// # Errors
    ///
    /// What a callback or a listener throws.
    pub fn post_persist(
        &self,
        class: &ClassMetadata,
        document: &Object,
        session: Option<&Object>,
    ) -> Result<(), Thrown> {
        if !self.lifecycle(class, event::POST_PERSIST, document, session)? {
            return Ok(());
        }
        for embedded in embedded_documents(class, document)? {
            let class = self.dm()?.get_class_metadata(embedded.class())?;
            self.post_persist(&class, &embedded, session)?;
        }
        Ok(())
    }

    /// `postRemove($class, $document, $session)`.
    ///
    /// # Errors
    ///
    /// What a callback or a listener throws.
    pub fn post_remove(
        &self,
        class: &ClassMetadata,
        document: &Object,
        session: Option<&Object>,
    ) -> Result<(), Thrown> {
        self.lifecycle(class, event::POST_REMOVE, document, session)
            .map(drop)
    }

    /// `postUpdate($class, $document, $session)`, and of the embedded
    /// documents that changed.
    ///
    /// # Errors
    ///
    /// What a callback or a listener throws.
    pub fn post_update(
        &self,
        class: &ClassMetadata,
        document: &Object,
        session: Option<&Object>,
    ) -> Result<(), Thrown> {
        if self.lifecycle(class, event::POST_UPDATE, document, session)? {
            self.cascade_post_update(class, document, session)?;
        }
        Ok(())
    }

    /// `prePersist($class, $document)`.
    ///
    /// # Errors
    ///
    /// What a callback or a listener throws.
    pub fn pre_persist(&self, class: &ClassMetadata, document: &Object) -> Result<(), Thrown> {
        self.lifecycle(class, event::PRE_PERSIST, document, None)
            .map(drop)
    }

    /// `preRemove($class, $document)`.
    ///
    /// # Errors
    ///
    /// What a callback or a listener throws.
    pub fn pre_remove(&self, class: &ClassMetadata, document: &Object) -> Result<(), Thrown> {
        self.lifecycle(class, event::PRE_REMOVE, document, None)
            .map(drop)
    }

    /// `preUpdate($class, $document, $session)`, and of the embedded
    /// documents that changed.
    ///
    /// # Errors
    ///
    /// What a callback or a listener throws.
    pub fn pre_update(
        &self,
        class: &ClassMetadata,
        document: &Object,
        session: Option<&Object>,
    ) -> Result<(), Thrown> {
        if !self.should_dispatch_event(document, event::PRE_UPDATE, session)? {
            return Ok(());
        }
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let args = || {
            PreUpdateEventArgs::new(
                document.clone(),
                dm.clone(),
                uow.get_document_change_set(document),
            )
            .with_session(session.cloned())
        };
        if class.has_lifecycle_callbacks(event::PRE_UPDATE) {
            class.invoke_lifecycle_callbacks(event::PRE_UPDATE, document, Some(&args()))?;
            uow.recompute_single_document_change_set(class, document)?;
        }
        self.dispatch_event(class, event::PRE_UPDATE, &args())?;
        for entry in embedded_documents(class, document)? {
            if uow.is_scheduled_for_insert(&entry) || uow.get_document_change_set(&entry).is_empty()
            {
                continue;
            }
            let entry_class = dm.get_class_metadata(entry.class())?;
            self.pre_update(&entry_class, &entry, session)?;
        }
        Ok(())
    }

    /// `cascadePostUpdate($class, $document, $session)`: `postPersist` for a
    /// new embedded document, else `postUpdate`.
    fn cascade_post_update(
        &self,
        class: &ClassMetadata,
        document: &Object,
        session: Option<&Object>,
    ) -> Result<(), Thrown> {
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        for entry in embedded_documents(class, document)? {
            if uow.get_document_change_set(&entry).is_empty()
                && !uow.has_scheduled_collections(&entry)
            {
                continue;
            }
            let entry_class = dm.get_class_metadata(entry.class())?;
            let name = if uow.is_scheduled_for_insert(&entry) {
                event::POST_PERSIST
            } else {
                event::POST_UPDATE
            };
            if self.lifecycle(&entry_class, name, &entry, session)? {
                self.cascade_post_update(&entry_class, &entry, session)?;
            }
        }
        Ok(())
    }

    /// The callbacks of the class, then the listeners: `false` when the
    /// event was sent before.
    fn lifecycle(
        &self,
        class: &ClassMetadata,
        name: &'static str,
        document: &Object,
        session: Option<&Object>,
    ) -> Result<bool, Thrown> {
        if !self.should_dispatch_event(document, name, session)? {
            return Ok(false);
        }
        let args =
            LifecycleEventArgs::new(document.clone(), self.dm()?).with_session(session.cloned());
        class.invoke_lifecycle_callbacks(name, document, Some(&args))?;
        self.dispatch_event(class, name, &args)?;
        Ok(true)
    }

    fn dispatch_event(
        &self,
        class: &ClassMetadata,
        name: &str,
        args: &dyn EventArgs,
    ) -> Result<(), Thrown> {
        if class.read().is_view {
            return Ok(());
        }
        self.send(name, args)
    }

    fn send(&self, name: &str, args: &dyn EventArgs) -> Result<(), Thrown> {
        self.dm()?
            .get_event_manager()
            .dispatch_event(name, Some(args))
            .map_err(event::listener_error)
    }

    fn should_dispatch_event(
        &self,
        document: &Object,
        name: &'static str,
        session: Option<&Object>,
    ) -> Result<bool, Thrown> {
        let mut state = self.state.lock().ignore_poison();
        let Some(expected) = &state.session else {
            return Ok(true);
        };
        if !session.is_some_and(|session| util::same(session, expected)) {
            return Err(mongodb_exception::transactional_session_mismatch());
        }
        // Mark the event as dispatched - no problem doing this if it already was dispatched
        let first = state.sent.insert((util::object_id(document), name));
        drop(state);
        Ok(first)
    }
}

//! `Doctrine\ODM\MongoDB\Tools\Console\Helper\DocumentManagerHelper`: the
//! console helper that gives commands a document manager.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Helper/DocumentManagerHelper.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager is a shared object"
)]

use std::sync::Arc;

use symfony_console::helper::helper_set::HelperInterface;

use crate::document_manager::DocumentManager;

/// `DocumentManagerHelper`.
#[derive(Debug, Clone)]
pub struct DocumentManagerHelper {
    dm: Arc<DocumentManager>,
}

impl DocumentManagerHelper {
    /// `getName()`.
    pub const NAME: &'static str = "documentManager";

    /// `new DocumentManagerHelper($dm)`.
    pub const fn new(dm: Arc<DocumentManager>) -> Self {
        Self { dm }
    }

    /// `getDocumentManager()`.
    pub const fn get_document_manager(&self) -> &Arc<DocumentManager> {
        &self.dm
    }
}

impl HelperInterface for DocumentManagerHelper {
    fn get_name(&self) -> &str {
        Self::NAME
    }
}

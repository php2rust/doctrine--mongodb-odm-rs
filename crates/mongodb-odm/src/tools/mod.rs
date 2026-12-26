//! `Doctrine\ODM\MongoDB\Tools`: the console commands and the listener that replaces the
//! targets of associations.
//!
//! Upstream: none

pub mod console;
pub mod resolve_target_document_listener;

pub use resolve_target_document_listener::ResolveTargetDocumentListener;

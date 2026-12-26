//! Rust port of [doctrine/mongodb-odm](https://github.com/doctrine/mongodb-odm),
//! the Doctrine MongoDB Object Document Mapper. `docs/differences.md` of the
//! repository lists the differences from PHP.
//!
//! Upstream: none

pub mod aggregation;
pub mod apm;
mod arguments;
mod array_collection;
pub mod configuration;
mod deprecation;
pub mod document_manager;
pub mod event;
pub mod hydrator;
pub mod id;
pub mod iterator;
pub mod lifecycle_event_manager;
pub mod lock_mode;
pub mod mapping;
pub mod mongodb_exception;
pub mod object;
pub mod persistent_collection;
pub mod persisters;
mod poison;
pub mod proxy;
pub mod query;
pub mod repository;
mod schema_exception;
pub mod schema_manager;
pub mod tools;
pub mod types;
pub mod unit_of_work;
mod util;
pub mod utility;
mod uuid;

pub use arguments::IntoArguments;
pub use configuration::Configuration;
pub use document_manager::DocumentManager;
pub use persistent_collection::PersistentCollection;
pub use proxy::ProxyFactory;
pub use repository::DocumentRepository;
pub use unit_of_work::UnitOfWork;

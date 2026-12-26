//! `Doctrine\ODM\MongoDB\Tools\Console\Command`. The trait
//! `CommandCompatibility` is for the signatures of Symfony 6 to 8: Rust has
//! nothing like it.
//!
//! Upstream: none

pub mod clear_cache;
mod generate;
pub mod generate_hydrators_command;
pub mod generate_persistent_collections_command;
pub mod generate_proxies_command;
#[cfg(feature = "query-command")]
pub mod query_command;
pub mod schema;

pub use generate_hydrators_command::GenerateHydratorsCommand;
pub use generate_persistent_collections_command::GeneratePersistentCollectionsCommand;
pub use generate_proxies_command::GenerateProxiesCommand;
#[cfg(feature = "query-command")]
pub use query_command::QueryCommand;

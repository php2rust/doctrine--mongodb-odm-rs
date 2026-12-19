//! `Doctrine\ODM\MongoDB\Tools\Console\Command\Schema`: the commands that
//! create and drop the databases, collections and indexes of the
//! documents.
//!
//! Not ported: the update, shard and validate commands.
//!
//! Upstream: none

pub mod abstract_command;
pub mod create_command;
pub mod drop_command;
pub mod search_index_wait_trait;

pub use create_command::CreateCommand;
pub use drop_command::DropCommand;

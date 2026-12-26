//! `LockMode`: how a document is locked.
//!
//! Upstream: doctrine/mongodb-odm src/LockMode.php

/// `LockMode::NONE`.
pub const NONE: i64 = 0;
/// `LockMode::OPTIMISTIC`.
pub const OPTIMISTIC: i64 = 1;
/// `LockMode::PESSIMISTIC_READ`.
pub const PESSIMISTIC_READ: i64 = 2;
/// `LockMode::PESSIMISTIC_WRITE`.
pub const PESSIMISTIC_WRITE: i64 = 4;

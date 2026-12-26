//! `trigger_deprecation()`: a silenced `E_USER_DEPRECATED` error.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{Thrown, error_handler};

/// `trigger_deprecation('doctrine/mongodb-odm', $version, $message)`.
///
/// # Errors
///
/// What an error handler throws.
pub(crate) fn trigger(version: &str, message: &str) -> Result<(), Thrown> {
    error_handler::silence(|| {
        error_handler::user_deprecated(format!("Since doctrine/mongodb-odm {version}: {message}"))
    })
}

/// The commit options that are deprecated: `UnitOfWork::DEPRECATED_WRITE_OPTIONS`.
pub(crate) const WRITE_OPTIONS: [&str; 3] = ["fsync", "safe", "w"];

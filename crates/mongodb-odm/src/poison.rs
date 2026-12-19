//! Lock poisoning: PHP has no locks, so a lock that a panic poisoned keeps
//! its state.
//!
//! Upstream: none

use std::sync::{LockResult, PoisonError};

/// Takes the guard of a lock, poisoned or not.
pub trait IgnorePoison<T> {
    /// The guard.
    fn ignore_poison(self) -> T;
}

impl<T> IgnorePoison<T> for LockResult<T> {
    #[expect(
        clippy::disallowed_methods,
        reason = "keeps the state of a lock poisoned by a panic elsewhere: PHP has no locks to poison"
    )]
    fn ignore_poison(self) -> T {
        self.unwrap_or_else(PoisonError::into_inner)
    }
}

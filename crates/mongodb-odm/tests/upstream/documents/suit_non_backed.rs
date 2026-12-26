//! Upstream: doctrine/mongodb-odm tests/Documents/SuitNonBacked.php

use crate::php::*;

const SUIT_NON_BACKED: &str = "Documents\\SuitNonBacked";

/// The classes of the file.
pub fn declare() {
    enumeration(
        SUIT_NON_BACKED,
        &[
            ("Hearts", Value::Null),
            ("Diamonds", Value::Null),
            ("Clubs", Value::Null),
            ("Spades", Value::Null),
        ],
    );
}

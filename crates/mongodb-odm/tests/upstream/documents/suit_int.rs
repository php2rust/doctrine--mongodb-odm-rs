//! Upstream: doctrine/mongodb-odm tests/Documents/SuitInt.php

use crate::php::*;

const SUIT_INT: &str = "Documents\\SuitInt";

/// The classes of the file.
pub fn declare() {
    enumeration(
        SUIT_INT,
        &[
            ("Hearts", 1.to_value()),
            ("Diamonds", 2.to_value()),
            ("Clubs", 3.to_value()),
            ("Spades", 4.to_value()),
        ],
    );
}

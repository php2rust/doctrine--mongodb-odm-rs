//! Upstream: doctrine/mongodb-odm tests/Documents/Suit.php

use crate::php::*;

const SUIT: &str = "Documents\\Suit";

/// The classes of the file.
pub fn declare() {
    enumeration(
        SUIT,
        &[
            ("Hearts", "H".to_value()),
            ("Diamonds", "D".to_value()),
            ("Clubs", "C".to_value()),
            ("Spades", "S".to_value()),
        ],
    );
}

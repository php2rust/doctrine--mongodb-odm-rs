//! Upstream: doctrine/mongodb-odm tests/Documents/CustomCollection.php

use crate::php::*;

const CUSTOM_COLLECTION: &str = "Documents\\CustomCollection";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(CUSTOM_COLLECTION).extends(ARRAY_COLLECTION).declare();
}

//! Upstream: doctrine/mongodb-odm tests/Documents/CustomRepository/Repository.php

use crate::php::*;

const REPOSITORY: &str = "Documents\\CustomRepository\\Repository";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";

/// The classes of the file.
pub fn declare() {
    class(REPOSITORY).extends(DOCUMENT_REPOSITORY).declare();
}

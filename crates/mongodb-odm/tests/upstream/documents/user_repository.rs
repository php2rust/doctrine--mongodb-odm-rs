//! Upstream: doctrine/mongodb-odm tests/Documents/UserRepository.php

use crate::php::*;

const USER_REPOSITORY: &str = "Documents\\UserRepository";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";

/// The classes of the file.
pub fn declare() {
    class(USER_REPOSITORY)
        .extends(DOCUMENT_REPOSITORY)
        .declare();
}

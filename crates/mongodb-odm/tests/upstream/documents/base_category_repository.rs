//! Upstream: doctrine/mongodb-odm tests/Documents/BaseCategoryRepository.php

use crate::php::*;

const BASE_CATEGORY_REPOSITORY: &str = "Documents\\BaseCategoryRepository";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";

/// The classes of the file.
pub fn declare() {
    class(BASE_CATEGORY_REPOSITORY)
        .extends(DOCUMENT_REPOSITORY)
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Tests/PersistentCollection/CollWithReturnType.php

use crate::php::*;

const COLL_WITH_RETURN_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\CollWithReturnType";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const DATE_TIME: &str = "DateTime";

/// The classes of the file.
pub fn declare() {
    class(COLL_WITH_RETURN_TYPE)
        .extends(ARRAY_COLLECTION)
        .method("getDate", |_, _| new(DATE_TIME, &[]))
        .declare();
}

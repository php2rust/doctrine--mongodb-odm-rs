//! Upstream: doctrine/mongodb-odm tests/Tests/PersistentCollection/CollNoReturnType.php

use crate::php::*;

const COLL_NO_RETURN_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\CollNoReturnType";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(COLL_NO_RETURN_TYPE)
        .extends(ARRAY_COLLECTION)
        .declare();
}

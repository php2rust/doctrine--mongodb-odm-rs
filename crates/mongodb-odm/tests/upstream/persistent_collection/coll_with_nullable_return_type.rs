//! Upstream: doctrine/mongodb-odm tests/Tests/PersistentCollection/CollWithNullableReturnType.php

use crate::php::*;

const COLL_WITH_NULLABLE_RETURN_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\CollWithNullableReturnType";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const DATE_TIME: &str = "DateTime";

/// The classes of the file.
pub fn declare() {
    class(COLL_WITH_NULLABLE_RETURN_TYPE)
        .extends(ARRAY_COLLECTION)
        .method("maybeGetDate", |_, _| {
            Ok(if rand(args![0, 1])?.is_truthy() {
                new(DATE_TIME, &[])?
            } else {
                Value::Null
            })
        })
        .declare();
}

//! Upstream: doctrine/mongodb-odm tests/Tests/PersistentCollection/CollWithPHP80Types.php

use crate::php::*;

const COLL_WITH_PHP80_TYPES: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistentCollection\\CollWithPHP80Types";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(COLL_WITH_PHP80_TYPES)
        .extends(ARRAY_COLLECTION)
        .method("mixed", |_, a| {
            let param_value = param(a, 0);
            Ok(param_value.clone())
        })
        .method("union", |_, a| {
            let param_value = param(a, 0);
            Ok(param_value.clone())
        })
        .method("static", |this, _| Ok(this.clone()))
        .method("nullableStatic", |this, _| Ok(this.clone()))
        .declare();
}

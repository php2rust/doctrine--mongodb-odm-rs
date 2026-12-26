//! Upstream: doctrine/mongodb-odm tests/Tests/Query/Filter/Filter.php

use crate::php::*;

const FILTER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Query\\Filter\\Filter";
const BSON_FILTER: &str = "Doctrine\\ODM\\MongoDB\\Query\\Filter\\BsonFilter";

/// The classes of the file.
pub fn declare() {
    class(FILTER).extends(BSON_FILTER)
        .method("addFilterCriteria", |this, a| {
        let class_value = param(a, 0);
        Ok(if identical(class_value.get("name")?, this.get("parameters")?.at("class")?) { array! { this.get("parameters")?.at("field")? => this.get("parameters")?.at("value")? } } else { array![] })
    })
        .declare();
}

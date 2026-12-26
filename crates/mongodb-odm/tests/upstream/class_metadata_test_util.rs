//! Upstream: doctrine/mongodb-odm tests/Tests/ClassMetadataTestUtil.php

use crate::php::*;

const CLASS_METADATA_TEST_UTIL: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ClassMetadataTestUtil";
const TYPE_STRING: &str = "string";
const CLASS_METADATA_STORAGE_STRATEGY_SET: &str = "set";

/// The classes of the file.
pub fn declare() {
    class(CLASS_METADATA_TEST_UTIL)
        .static_method("getFieldMapping", |a| {
        let mapping = param(a, 0);
        let default_field_mapping = array! { "type" => TYPE_STRING, "fieldName" => "name", "name" => "name", "isCascadeRemove" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeMerge" => false, "isCascadeDetach" => false, "isOwningSide" => false, "isInverseSide" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET };


        ops::add(&mapping.clone(), &default_field_mapping.clone())
    })
        .declare();
}

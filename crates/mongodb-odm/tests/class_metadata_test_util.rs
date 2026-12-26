//! Upstream: doctrine/mongodb-odm tests/Tests/ClassMetadataTestUtil.php

use php2rs_compatibility_tools::value::{PhpArray, php_array};
use php2rs_doctrine_mongodb_odm::mapping::class_metadata;
use php2rs_doctrine_mongodb_odm::types;

/// `ClassMetadataTestUtil::getFieldMapping($mapping)`.
pub fn get_field_mapping(mapping: PhpArray) -> PhpArray {
    let defaults = php_array! {
        "type" => types::STRING,
        "fieldName" => "name",
        "name" => "name",
        "isCascadeRemove" => false,
        "isCascadePersist" => false,
        "isCascadeRefresh" => false,
        "isCascadeMerge" => false,
        "isCascadeDetach" => false,
        "isOwningSide" => false,
        "isInverseSide" => false,
        "strategy" => class_metadata::STORAGE_STRATEGY_SET,
    };
    let mut result = mapping;
    for (key, value) in defaults.iter() {
        if result.get(key).is_none() {
            result.insert(key.clone(), value.clone());
        }
    }
    result
}

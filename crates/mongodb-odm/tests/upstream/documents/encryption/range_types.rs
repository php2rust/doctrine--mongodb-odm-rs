//! Upstream: doctrine/mongodb-odm tests/Documents/Encryption/RangeTypes.php

use crate::php::*;

const RANGE_TYPES: &str = "Documents\\Encryption\\RangeTypes";
const TYPE_INT: &str = "int";
const ENCRYPT_QUERY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\EncryptQuery";
const TYPE_INT64: &str = "int64";
const TYPE_FLOAT: &str = "float";
const TYPE_DECIMAL128: &str = "decimal128";
const DECIMAL128: &str = "MongoDB\\BSON\\Decimal128";
const TYPE_DATE_IMMUTABLE: &str = "date_immutable";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";

/// The classes of the file.
pub fn declare() {
    // Test all supported types for range encrypted queries.
    //
    // @see https://www.mongodb.com/docs/manual/core/queryable-encryption/reference/supported-operations/#supported-and-unsupported-bson-types
    class(RANGE_TYPES)
        .attribute("Document", named! {})
        .property(typed_property("id", "string")
            .attribute("Id", named! {}))
        .property(typed_property("intField", "int")
            .attribute("Field", named! { r#type: TYPE_INT })
            .attribute("Encrypt", named! { queryType: enum_case(ENCRYPT_QUERY, "Range"), min: 5, max: 10 }))
        .property(typed_property("int64Field", "int")
            .attribute("Field", named! { r#type: TYPE_INT64 })
            .attribute("Encrypt", named! { queryType: enum_case(ENCRYPT_QUERY, "Range"), min: 5, max: 9_223_372_036_854_775_802_i64 }))
        .property(typed_property("floatField", "float")
            .attribute("Field", named! { r#type: TYPE_FLOAT })
            .attribute("Encrypt", named! { queryType: enum_case(ENCRYPT_QUERY, "Range"), min: 5.5, max: 10.5, precision: 1 }))
        .property(typed_property("decimalField", "MongoDB\\BSON\\Decimal128")
            .attribute("Field", named! { r#type: TYPE_DECIMAL128 })
            .attribute("Encrypt", named! { queryType: enum_case(ENCRYPT_QUERY, "Range"), min: new(DECIMAL128, args!["0.1"]).unwrap(), max: new(DECIMAL128, args!["0.2"]).unwrap(), precision: 2 }))
        .property(typed_property("dateField", "DateTimeImmutable")
            .attribute("Field", named! { r#type: TYPE_DATE_IMMUTABLE })
            .attribute("Encrypt", named! { queryType: enum_case(ENCRYPT_QUERY, "Range"), min: new(DATE_TIME_IMMUTABLE, args!["2000-01-01 00:00:00"]).unwrap(), max: new(DATE_TIME_IMMUTABLE, args!["2100-01-01 00:00:00"]).unwrap(), sparsity: 1, trimFactor: 3, contention: 4 }))
        .declare();
}

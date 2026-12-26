//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Driver/AbstractDriverTestCase.php

use crate::php::*;

const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const USER: &str = "TestDocuments\\User";
const CLASS_METADATA_STORAGE_STRATEGY_SET: &str = "set";
const ADDRESS: &str = "Documents\\Address";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL: &str = "pushAll";
const CLASS_METADATA_REFERENCE_STORE_AS_ID: &str = "id";
const PROFILE: &str = "Documents\\Profile";
const CLASS_METADATA_REFERENCE_STORE_AS_DB_REF: &str = "dbRef";
const ACCOUNT: &str = "Documents\\Account";
const GROUP: &str = "Documents\\Group";
const EMBEDDED_DOCUMENT: &str = "TestDocuments\\EmbeddedDocument";
const QUERY_RESULT_DOCUMENT: &str = "TestDocuments\\QueryResultDocument";
const PARTIAL_FILTER_DOCUMENT: &str = "TestDocuments\\PartialFilterDocument";
const PRIMED_COLLECTION_DOCUMENT: &str = "TestDocuments\\PrimedCollectionDocument";
const NULLABLE_FIELDS_DOCUMENT: &str = "TestDocuments\\NullableFieldsDocument";
const CLASS_METADATA_EMBED_ONE: i64 = 3;
const CLASS_METADATA_ONE: &str = "one";
const CLASS_METADATA_EMBED_MANY: i64 = 4;
const CLASS_METADATA_MANY: &str = "many";
const CLASS_METADATA_REFERENCE_ONE: i64 = 1;
const CLASS_METADATA_REFERENCE_MANY: i64 = 2;
const PATIENT_RECORD: &str = "Documents\\Encryption\\PatientRecord";
const ENCRYPT_QUERY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\EncryptQuery";
const CLIENT_CARD: &str = "Documents\\Encryption\\ClientCard";
const RANGE_TYPES: &str = "Documents\\Encryption\\RangeTypes";
const INT64: &str = "MongoDB\\BSON\\Int64";
const DECIMAL128: &str = "MongoDB\\BSON\\Decimal128";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const DATE_TIME_IMMUTABLE: &str = "DateTimeImmutable";

pub fn setUp(_: &Case, _: &[Value]) -> R {
    // implement driver setup and metadata read
    Ok(Value::Null)
}

pub fn tearDown(this: &Case, _: &[Value]) -> R {
    this.set("driver", Value::Null)?;
    Ok(Value::Null)
}

pub fn testDriver(this: &Case, _: &[Value]) -> R<()> {
    let mut class_metadata = new(CLASS_METADATA, args![USER])?;
    this.get("driver")?
        .call("loadMetadataForClass", args![USER, class_metadata])?;

    assert_equals(
        array! { "fieldName" => "id", "id" => true, "name" => "_id", "type" => "id", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false },
        class_metadata.get("fieldMappings")?.at("id")?,
    );

    assert_equals(
        array! { "fieldName" => "username", "name" => "username", "type" => "string", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "unique" => true, "sparse" => true, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET },
        class_metadata.get("fieldMappings")?.at("username")?,
    );

    assert_equals(
        array![
            array! { "keys" => array! { "username" => 1 }, "options" => array! { "unique" => true, "sparse" => true } }
        ],
        class_metadata.call("getIndexes", &[])?,
    );

    assert_equals(
        array! { "fieldName" => "createdAt", "name" => "createdAt", "type" => "date", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET },
        class_metadata.get("fieldMappings")?.at("createdAt")?,
    );

    assert_equals(
        array! { "fieldName" => "tags", "name" => "tags", "type" => "collection", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET },
        class_metadata.get("fieldMappings")?.at("tags")?,
    );

    assert_equals(
        array! { "association" => 3, "fieldName" => "address", "name" => "address", "type" => "one", "embedded" => true, "targetDocument" => ADDRESS, "collectionClass" => Value::Null, "isCascadeDetach" => true, "isCascadeMerge" => true, "isCascadePersist" => true, "isCascadeRefresh" => true, "isCascadeRemove" => true, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET, "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("address")?,
    );

    assert_equals(
        array! { "association" => 4, "fieldName" => "phonenumbers", "name" => "phonenumbers", "type" => "many", "embedded" => true, "targetDocument" => PHONENUMBER, "collectionClass" => Value::Null, "isCascadeDetach" => true, "isCascadeMerge" => true, "isCascadePersist" => true, "isCascadeRefresh" => true, "isCascadeRemove" => true, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL, "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("phonenumbers")?,
    );

    assert_equals(
        array! { "association" => 1, "fieldName" => "profile", "name" => "profile", "type" => "one", "reference" => true, "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_ID, "targetDocument" => PROFILE, "collectionClass" => Value::Null, "cascade" => array!["remove", "persist", "refresh", "merge", "detach"], "isCascadeDetach" => true, "isCascadeMerge" => true, "isCascadePersist" => true, "isCascadeRefresh" => true, "isCascadeRemove" => true, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET, "inversedBy" => Value::Null, "mappedBy" => Value::Null, "repositoryMethod" => Value::Null, "limit" => Value::Null, "skip" => Value::Null, "orphanRemoval" => true, "prime" => array![], "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("profile")?,
    );

    assert_equals(
        array! { "association" => 1, "fieldName" => "account", "name" => "account", "type" => "one", "reference" => true, "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_DB_REF, "targetDocument" => ACCOUNT, "collectionClass" => Value::Null, "cascade" => array!["remove", "persist", "refresh", "merge", "detach"], "isCascadeDetach" => true, "isCascadeMerge" => true, "isCascadePersist" => true, "isCascadeRefresh" => true, "isCascadeRemove" => true, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET, "inversedBy" => Value::Null, "mappedBy" => Value::Null, "repositoryMethod" => Value::Null, "limit" => Value::Null, "skip" => Value::Null, "orphanRemoval" => false, "prime" => array![], "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("account")?,
    );

    assert_equals(
        array! { "association" => 2, "fieldName" => "groups", "name" => "groups", "type" => "many", "reference" => true, "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_DB_REF, "targetDocument" => GROUP, "collectionClass" => Value::Null, "cascade" => array!["remove", "persist", "refresh", "merge", "detach"], "isCascadeDetach" => true, "isCascadeMerge" => true, "isCascadePersist" => true, "isCascadeRefresh" => true, "isCascadeRemove" => true, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL, "inversedBy" => Value::Null, "mappedBy" => Value::Null, "repositoryMethod" => Value::Null, "limit" => Value::Null, "skip" => Value::Null, "orphanRemoval" => false, "prime" => array![], "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("groups")?,
    );

    assert_equals(
        array! { "postPersist" => array!["doStuffOnPostPersist", "doOtherStuffOnPostPersist"], "prePersist" => array!["doStuffOnPrePersist"] },
        class_metadata.get("lifecycleCallbacks")?,
    );

    assert_equals(
        array! { "doStuffOnAlsoLoad" => array!["unmappedField"] },
        class_metadata.get("alsoLoadMethods")?,
    );

    class_metadata = new(CLASS_METADATA, args![EMBEDDED_DOCUMENT])?;
    this.get("driver")?.call(
        "loadMetadataForClass",
        args![EMBEDDED_DOCUMENT, class_metadata],
    )?;

    assert_equals(
        array! { "fieldName" => "name", "name" => "name", "type" => "string", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET },
        class_metadata.get("fieldMappings")?.at("name")?,
    );

    class_metadata = new(CLASS_METADATA, args![QUERY_RESULT_DOCUMENT])?;
    this.get("driver")?.call(
        "loadMetadataForClass",
        args![QUERY_RESULT_DOCUMENT, class_metadata],
    )?;

    assert_equals(
        array! { "fieldName" => "name", "name" => "name", "type" => "string", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET },
        class_metadata.get("fieldMappings")?.at("name")?,
    );

    assert_equals(
        array! { "fieldName" => "count", "name" => "count", "type" => "int", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET },
        class_metadata.get("fieldMappings")?.at("count")?,
    );
    Ok(())
}

pub fn testPartialFilterExpressions(this: &Case, _: &[Value]) -> R<()> {
    let class_metadata = new(CLASS_METADATA, args![PARTIAL_FILTER_DOCUMENT])?;
    this.get("driver")?.call(
        "loadMetadataForClass",
        args![PARTIAL_FILTER_DOCUMENT, class_metadata],
    )?;

    assert_equals(
        array![
            array! { "keys" => array! { "fieldA" => 1 }, "options" => array! { "partialFilterExpression" => array! { "version" => array! { "$gt" => 1 }, "discr" => array! { "$eq" => "default" }, "parent" => array! { "$eq" => Value::Null } } } },
            array! { "keys" => array! { "fieldB" => 1 }, "options" => array! { "partialFilterExpression" => array! { "$and" => array![array! { "version" => array! { "$gt" => 1 } }, array! { "discr" => array! { "$eq" => "default" } }] } } },
            array! { "keys" => array! { "fieldC" => 1 }, "options" => array! { "partialFilterExpression" => array! { "embedded" => array! { "foo" => "bar" } } } }
        ],
        class_metadata.call("getIndexes", &[])?,
    );
    Ok(())
}

pub fn testCollectionPrimers(this: &Case, _: &[Value]) -> R<()> {
    let class_metadata = new(CLASS_METADATA, args![PRIMED_COLLECTION_DOCUMENT])?;
    this.get("driver")?.call(
        "loadMetadataForClass",
        args![PRIMED_COLLECTION_DOCUMENT, class_metadata],
    )?;

    assert_equals(
        array! { "association" => 2, "fieldName" => "references", "name" => "references", "type" => "many", "reference" => true, "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_DB_REF, "targetDocument" => PRIMED_COLLECTION_DOCUMENT, "collectionClass" => Value::Null, "cascade" => array![], "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL, "inversedBy" => Value::Null, "mappedBy" => Value::Null, "repositoryMethod" => Value::Null, "limit" => Value::Null, "skip" => Value::Null, "orphanRemoval" => false, "prime" => array![], "storeEmptyArray" => true },
        class_metadata.get("fieldMappings")?.at("references")?,
    );

    assert_equals(
        array! { "association" => 2, "fieldName" => "inverseMappedBy", "name" => "inverseMappedBy", "type" => "many", "reference" => true, "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_DB_REF, "targetDocument" => PRIMED_COLLECTION_DOCUMENT, "collectionClass" => Value::Null, "cascade" => array![], "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => true, "isOwningSide" => false, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL, "inversedBy" => Value::Null, "mappedBy" => "references", "repositoryMethod" => Value::Null, "limit" => Value::Null, "skip" => Value::Null, "orphanRemoval" => false, "prime" => array!["references"], "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("inverseMappedBy")?,
    );
    Ok(())
}

pub fn testNullableFieldsMapping(this: &Case, _: &[Value]) -> R<()> {
    let class_metadata = new(CLASS_METADATA, args![NULLABLE_FIELDS_DOCUMENT])?;
    this.get("driver")?.call(
        "loadMetadataForClass",
        args![NULLABLE_FIELDS_DOCUMENT, class_metadata],
    )?;

    assert_equals(
        array! { "fieldName" => "username", "name" => "username", "type" => "string", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => true, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET },
        class_metadata.get("fieldMappings")?.at("username")?,
    );

    assert_equals(
        array! { "association" => CLASS_METADATA_EMBED_ONE, "fieldName" => "address", "name" => "address", "type" => CLASS_METADATA_ONE, "embedded" => true, "targetDocument" => ADDRESS, "collectionClass" => Value::Null, "isCascadeDetach" => true, "isCascadeMerge" => true, "isCascadePersist" => true, "isCascadeRefresh" => true, "isCascadeRemove" => true, "isInverseSide" => false, "isOwningSide" => true, "nullable" => true, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET, "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("address")?,
    );

    assert_equals(
        array! { "association" => CLASS_METADATA_EMBED_MANY, "fieldName" => "phonenumbers", "name" => "phonenumbers", "type" => CLASS_METADATA_MANY, "embedded" => true, "targetDocument" => PHONENUMBER, "collectionClass" => Value::Null, "isCascadeDetach" => true, "isCascadeMerge" => true, "isCascadePersist" => true, "isCascadeRefresh" => true, "isCascadeRemove" => true, "isInverseSide" => false, "isOwningSide" => true, "nullable" => true, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL, "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("phonenumbers")?,
    );

    assert_equals(
        array! { "association" => CLASS_METADATA_REFERENCE_ONE, "fieldName" => "profile", "name" => "profile", "type" => CLASS_METADATA_ONE, "reference" => true, "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_DB_REF, "targetDocument" => PROFILE, "collectionClass" => Value::Null, "cascade" => array![], "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => true, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET, "inversedBy" => Value::Null, "mappedBy" => Value::Null, "repositoryMethod" => Value::Null, "limit" => Value::Null, "skip" => Value::Null, "orphanRemoval" => false, "prime" => array![], "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("profile")?,
    );

    assert_equals(
        array! { "association" => CLASS_METADATA_REFERENCE_MANY, "fieldName" => "groups", "name" => "groups", "type" => CLASS_METADATA_MANY, "reference" => true, "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_DB_REF, "targetDocument" => GROUP, "collectionClass" => Value::Null, "cascade" => array![], "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => true, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL, "inversedBy" => Value::Null, "mappedBy" => Value::Null, "repositoryMethod" => Value::Null, "limit" => Value::Null, "skip" => Value::Null, "orphanRemoval" => false, "prime" => array![], "storeEmptyArray" => false },
        class_metadata.get("fieldMappings")?.at("groups")?,
    );
    Ok(())
}

pub fn testEncryptFieldMapping(this: &Case, _: &[Value]) -> R<()> {
    let class_metadata = new(CLASS_METADATA, args![PATIENT_RECORD])?;
    this.get("driver")?.call(
        "loadMetadataForClass",
        args![PATIENT_RECORD, class_metadata],
    )?;

    assert_false(class_metadata.get("isEncrypted")?);

    assert_same(
        array! { "queryType" => enum_case(ENCRYPT_QUERY, "Equality") },
        class_metadata
            .get("fieldMappings")?
            .at("ssn")?
            .at("encrypt")?,
    );

    assert_same(
        array![],
        class_metadata
            .get("fieldMappings")?
            .at("billing")?
            .at("encrypt")?,
    );

    assert_same(
        array! { "queryType" => enum_case(ENCRYPT_QUERY, "Range"), "sparsity" => 1, "trimFactor" => 4, "min" => 100, "max" => 2000 },
        class_metadata
            .get("fieldMappings")?
            .at("billingAmount")?
            .at("encrypt")?,
    );
    Ok(())
}

pub fn testEncryptEmbeddedDocumentMapping(this: &Case, _: &[Value]) -> R<()> {
    let class_metadata = new(CLASS_METADATA, args![CLIENT_CARD])?;
    this.get("driver")?
        .call("loadMetadataForClass", args![CLIENT_CARD, class_metadata])?;

    assert_true(class_metadata.get("isEncrypted")?);

    assert_array_not_has_key("encrypt", class_metadata.get("fieldMappings")?.at("type")?);
    assert_array_not_has_key(
        "encrypt",
        class_metadata.get("fieldMappings")?.at("number")?,
    );
    Ok(())
}

pub fn testEncryptQueryRangeTypes(this: &Case, _: &[Value]) -> R<()> {
    let class_metadata = new(CLASS_METADATA, args![RANGE_TYPES])?;
    this.get("driver")?
        .call("loadMetadataForClass", args![RANGE_TYPES, class_metadata])?;

    assert_equals(
        array! { "queryType" => enum_case(ENCRYPT_QUERY, "Range"), "min" => 5, "max" => 10 },
        class_metadata
            .get("fieldMappings")?
            .at("intField")?
            .at("encrypt")?,
    );

    assert_equals(
        array! { "queryType" => enum_case(ENCRYPT_QUERY, "Range"), "min" => new(INT64, args![5])?, "max" => new(INT64, args![9_223_372_036_854_775_802_i64])? },
        class_metadata
            .get("fieldMappings")?
            .at("int64Field")?
            .at("encrypt")?,
    );

    assert_equals(
        array! { "queryType" => enum_case(ENCRYPT_QUERY, "Range"), "min" => 5.5, "max" => 10.5 },
        class_metadata
            .get("fieldMappings")?
            .at("floatField")?
            .at("encrypt")?,
    );

    assert_equals(
        array! { "queryType" => enum_case(ENCRYPT_QUERY, "Range"), "min" => new(DECIMAL128, args!["0.1"])?, "max" => new(DECIMAL128, args!["0.2"])? },
        class_metadata
            .get("fieldMappings")?
            .at("decimalField")?
            .at("encrypt")?,
    );

    assert_equals(
        array! { "queryType" => enum_case(ENCRYPT_QUERY, "Range"), "min" => new(UTC_DATE_TIME, args![new(DATE_TIME_IMMUTABLE, args!["2000-01-01 00:00:00"])?])?, "max" => new(UTC_DATE_TIME, args![new(DATE_TIME_IMMUTABLE, args!["2100-01-01 00:00:00"])?])? },
        class_metadata
            .get("fieldMappings")?
            .at("dateField")?
            .at("encrypt")?,
    );
    Ok(())
}

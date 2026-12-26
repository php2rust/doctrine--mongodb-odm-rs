//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/ClassMetadataTest.php

use crate::php::{test_case as base, *};

const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const CMS_USER: &str = "Documents\\CmsUser";
const LEGACY_REFLECTION_FIELDS: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\LegacyReflectionFields";
const REFLECTION_CLASS: &str = "ReflectionClass";
const CLASS_METADATA_INHERITANCE_TYPE_NONE: i64 = 1;
const CLASS_METADATA_INHERITANCE_TYPE_SINGLE_COLLECTION: i64 = 2;
const USER: &str = "Documents\\User";
const USER_NAME: &str = "Documents\\UserName";
const STD_CLASS: &str = "stdClass";
const USER_REPOSITORY: &str = "Documents\\UserRepository";
const BAR: &str = "Documents\\Bars\\Bar";
const DOCUMENT: &str = "MongoDB\\BSON\\Document";
const CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN: &str = "warn";
const CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_OFF: &str = "off";
const EXTENDED_CLASS_METADATA: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ExtendedClassMetadata";
const ACCOUNT: &str = "Documents\\Account";
const USER_TYPED: &str = "Documents\\UserTyped";
const TYPE_STRING: &str = "string";
const TYPE_DATE: &str = "date";
const TYPE_DATE_IMMUTABLE: &str = "date_immutable";
const TYPE_HASH: &str = "hash";
const TYPE_BOOL: &str = "bool";
const TYPE_FLOAT: &str = "float";
const TYPE_INT: &str = "int";
const CUSTOM_COLLECTION: &str = "Documents\\CustomCollection";
const CARD: &str = "Documents\\Card";
const SUIT: &str = "Documents\\Suit";
const SUIT_INT: &str = "Documents\\SuitInt";
const ENUM_PROPERTY_ACCESSOR: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\EnumPropertyAccessor";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const ANONYMOUS262: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous262";
const ANONYMOUS282: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous282";
const SUIT_NON_BACKED: &str = "Documents\\SuitNonBacked";
const DOCTRINE_GLOBAL_ARTICLE: &str = "DoctrineGlobal_Article";
const DOCTRINE_GLOBAL_USER: &str = "DoctrineGlobal_User";
const CMS_GROUP: &str = "Documents\\CmsGroup";
const REFLECTION_EXCEPTION: &str = "ReflectionException";
const ANONYMOUS449: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous449";
const CLASS_METADATA_DEFAULT_DISCRIMINATOR_FIELD: &str = "_doctrine_class_name";
const ALBUM: &str = "Documents\\Album";
const CLASS_METADATA_TEST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest";
const REPOSITORY: &str = "Documents\\CustomRepository\\Repository";
const TEST_CUSTOM_REPOSITORY_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\TestCustomRepositoryClass";
const EMBEDDED_ASSOCIATIONS_CASCADE_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\EmbeddedAssociationsCascadeTest";
const EMBED_WITH_CASCADE_TEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\EmbedWithCascadeTest";
const ADDRESS: &str = "Documents\\Address";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const EVENTS_PREPERSIST: &str = "prePersist";
const SPECIAL_USER: &str = "Documents\\SpecialUser";
const CLASS_METADATA_REFERENCE_STORE_AS_ID: &str = "id";
const ANONYMOUS731: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous731";
const CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET: &str = "atomicSet";
const ANONYMOUS751: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous751";
const COLLECTION_HELPER_DEFAULT_STRATEGY: &str = "pushAll";
const CLASS_METADATA_TEST_UTIL: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ClassMetadataTestUtil";
const CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL: &str = "pushAll";
const CLASS_METADATA_INHERITANCE_TYPE_COLLECTION_PER_CLASS: i64 = 3;
const ANONYMOUS909: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous909";
const CLASS_METADATA_STORAGE_STRATEGY_INCREMENT: &str = "increment";
const ANONYMOUS927: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous927";
const ANONYMOUS944: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous944";
const ANONYMOUS958: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous958";
const ANONYMOUS972: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest\\Anonymous972";
const CLASS_METADATA_SCHEMA_VALIDATION_ACTION_ERROR: &str = "error";
const CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_STRICT: &str = "strict";
const CLASS_METADATA_DEFAULT_SEARCH_INDEX_NAME: &str = "default";
const CLASS_METADATA_VECTOR_SIMILARITY_COSINE: &str = "cosine";
const CLASS_METADATA_VECTOR_AUTOEMBEDDING_MODALITY_TEXT: &str = "text";
const TIME_SERIES_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\TimeSeriesTestDocument";
const TIME_SERIES: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Annotations\\TimeSeries";
const GRANULARITY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\TimeSeries\\Granularity";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";

/// The classes of the file.
pub fn declare() {
    class(TEST_CUSTOM_REPOSITORY_CLASS)
        .extends(DOCUMENT_REPOSITORY)
        .declare();
    class(EMBED_WITH_CASCADE_TEST)
        .property(property("address"))
        .declare();
    class(EMBEDDED_ASSOCIATIONS_CASCADE_TEST)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("address").attribute("EmbedOne", named! { targetDocument: ADDRESS }))
        .property(property("addresses").attribute("EmbedOne", named! { targetDocument: ADDRESS }))
        .declare();
    class(TIME_SERIES_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(
            typed_property("id", "?string")
                .default(Value::Null)
                .attribute("Id", named! {}),
        )
        .property(typed_property("time", "DateTime").attribute("Field", named! {}))
        .property(typed_property("metadata", "string").attribute("Field", named! {}))
        .declare();
    class(EXTENDED_CLASS_METADATA)
        .extends(CLASS_METADATA)
        .property(typed_property("customProperty", "string"))
        .method("__sleep", |this, _| {
            array_merge(args![
                call_parent(CLASS_METADATA, this, "__sleep", &[])?,
                array!["customProperty"]
            ])
        })
        .declare();
    class(ANONYMOUS262).property(property("enum")).declare();
    class(ANONYMOUS282).property(property("enum")).declare();
    class(ANONYMOUS449)
        .property(property("assoc"))
        .property(property("assocWithTargetDocument"))
        .property(property("assocWithDiscriminatorField"))
        .declare();
    class(ANONYMOUS731).property(property("many")).declare();
    class(ANONYMOUS751).property(property("many")).declare();
    class(ANONYMOUS909).property(property("inc")).declare();
    class(ANONYMOUS927)
        .property(property("collection"))
        .declare();
    class(ANONYMOUS944)
        .property(property("embedMany"))
        .declare();
    class(ANONYMOUS958)
        .property(property("referenceMany"))
        .declare();
    class(ANONYMOUS972)
        .property(property("contentType"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\ClassMetadataTest",
    ..TestClass::BASE
};

#[test]
fn testClassMetadataInstanceSerialization() {
    run(&TEST, "testClassMetadataInstanceSerialization", |_| {
        let mut cm = new(CLASS_METADATA, args![CMS_USER])?;

        // Test initial state
        assert_instance_of(
            LEGACY_REFLECTION_FIELDS,
            cm.call("getReflectionProperties", &[])?,
        );
        assert_empty(cm.call("getPropertyAccessors", &[])?);
        assert_instance_of(REFLECTION_CLASS, cm.get("reflClass")?);
        assert_equals(CMS_USER, cm.get("name")?);
        assert_equals(CMS_USER, cm.get("rootDocumentName")?);
        assert_equals(array![], cm.get("subClasses")?);
        assert_equals(array![], cm.get("parentClasses")?);
        assert_equals(
            CLASS_METADATA_INHERITANCE_TYPE_NONE,
            cm.get("inheritanceType")?,
        );

        // Customize state
        cm.call(
            "setInheritanceType",
            args![CLASS_METADATA_INHERITANCE_TYPE_SINGLE_COLLECTION],
        )?;
        cm.call("setSubclasses", args![array![USER, USER_NAME]])?;
        cm.call("setParentClasses", args![array![STD_CLASS]])?;
        cm.call("setCustomRepositoryClass", args![USER_REPOSITORY])?;
        cm.call("setDiscriminatorField", args!["disc"])?;
        cm.call(
            "mapOneEmbedded",
            args![array! { "fieldName" => "phonenumbers", "targetDocument" => BAR }],
        )?;
        cm.call("setShardKey", args![array! { "_id" => "1" }])?;
        cm.call("setCollectionCapped", args![true])?;
        cm.call("setCollectionMax", args![1000])?;
        cm.call("setCollectionSize", args![500])?;
        cm.call("setLockable", args![true])?;
        cm.call("setLockField", args!["lock"])?;
        cm.call("setVersioned", args![true])?;
        cm.call("setVersionField", args!["version"])?;
        let validator_json = r#"{ "$and": [ { "email": { "$regularExpression" : { "pattern": "@mongodb\\.com$", "options": "" } } } ] }"#.to_value();
        cm.call(
            "setValidator",
            args![call_static(DOCUMENT, "fromJSON", args![validator_json])?.call("toPHP", &[])?],
        )?;
        cm.call(
            "setValidationAction",
            args![CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN],
        )?;
        cm.call(
            "setValidationLevel",
            args![CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_OFF],
        )?;
        cm.set("isEncrypted", true)?;
        cm.call("addSearchIndex", args![array! { "mappings" => array! { "fields" => array! { "title" => array! { "type" => "string" } } } }, "custom_name"])?;
        assert_is_array(cm.call("getFieldMapping", args!["phonenumbers"])?);
        assert_count(1, cm.get("fieldMappings")?);
        assert_count(1, cm.get("associationMappings")?);

        let serialized = serialize(args![cm])?;
        cm = unserialize(args![serialized])?;

        // Check state
        assert_instance_of(
            LEGACY_REFLECTION_FIELDS,
            cm.call("getReflectionProperties", &[])?,
        );
        assert_not_empty(cm.call("getPropertyAccessors", &[])?);
        assert_instance_of(REFLECTION_CLASS, cm.get("reflClass")?);
        assert_equals(CMS_USER, cm.get("name")?);
        assert_equals(STD_CLASS, cm.get("rootDocumentName")?);
        assert_equals(array![USER, USER_NAME], cm.get("subClasses")?);
        assert_equals(array![STD_CLASS], cm.get("parentClasses")?);
        assert_equals(USER_REPOSITORY, cm.get("customRepositoryClassName")?);
        assert_equals("disc", cm.get("discriminatorField")?);
        assert_is_array(cm.call("getFieldMapping", args!["phonenumbers"])?);
        assert_count(1, cm.get("fieldMappings")?);
        assert_count(1, cm.get("associationMappings")?);
        assert_equals(
            array! { "keys" => array! { "_id" => 1 }, "options" => array![] },
            cm.call("getShardKey", &[])?,
        );
        let mapping = cm.call("getFieldMapping", args!["phonenumbers"])?;
        assert_equals(BAR, mapping.at("targetDocument")?);
        assert_true(cm.call("getCollectionCapped", &[])?);
        assert_equals(1000, cm.call("getCollectionMax", &[])?);
        assert_equals(500, cm.call("getCollectionSize", &[])?);
        assert_equals(true, cm.get("isLockable")?);
        assert_equals("lock", cm.get("lockField")?);
        assert_equals(true, cm.get("isVersioned")?);
        assert_equals("version", cm.get("versionField")?);
        assert_equals(
            call_static(DOCUMENT, "fromJSON", args![validator_json])?.call("toPHP", &[])?,
            cm.call("getValidator", &[])?,
        );
        assert_equals(
            CLASS_METADATA_SCHEMA_VALIDATION_ACTION_WARN,
            cm.call("getValidationAction", &[])?,
        );
        assert_equals(
            CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_OFF,
            cm.call("getValidationLevel", &[])?,
        );
        assert_true(cm.get("isEncrypted")?);
        assert_same(
            array![
                array! { "definition" => array! { "mappings" => array! { "fields" => array! { "title" => array! { "type" => "string" } } } }, "name" => "custom_name", "type" => "search" }
            ],
            cm.call("getSearchIndexes", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testExtendingClassMetadata() {
    run(&TEST, "testExtendingClassMetadata", |_| {
        let mut deprecations = Value::Null;
        let mut cm = new(EXTENDED_CLASS_METADATA, args![CMS_USER])?;
        cm.call("setCollection", args!["custom_collection"])?;
        cm.set("customProperty", "some_value")?;

        let serialized = {
            let captured = capture_deprecations(
                &({
                    let cm = cm.clone();
                    closure(move |_| serialize(args![cm]))
                }),
            )?;
            deprecations = captured.1;
            captured.0
        };
        cm = unserialize(args![serialized])?;

        assert_instance_of(EXTENDED_CLASS_METADATA, &cm);
        assert_same(CMS_USER, cm.get("name")?);
        assert_same("custom_collection", cm.call("getCollection", &[])?);
        assert_same("some_value", cm.get("customProperty")?);

        assert_same(
            array![
                "Since doctrine/mongodb-odm 2.16: The method __sleep() is deprecated. Implement and use Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata::__serialize() instead."
            ],
            &deprecations,
        );
        Ok(())
    });
}

#[test]
fn testOwningSideAndInverseSide() {
    run(&TEST, "testOwningSideAndInverseSide", |_| {
        let mut cm = new(CLASS_METADATA, args![USER])?;
        cm.call("mapOneReference", args![array! { "fieldName" => "account", "targetDocument" => ACCOUNT, "inversedBy" => "user" }])?;
        assert_true(cm.get("fieldMappings")?.at("account")?.at("isOwningSide")?);

        cm = new(CLASS_METADATA, args![ACCOUNT])?;
        cm.call("mapOneReference", args![array! { "fieldName" => "user", "targetDocument" => ACCOUNT, "mappedBy" => "account" }])?;
        assert_true(cm.get("fieldMappings")?.at("user")?.at("isInverseSide")?);
        Ok(())
    });
}

#[test]
fn testFieldIsNullable() {
    run(&TEST, "testFieldIsNullable", |_| {
        let cm = new(CLASS_METADATA, args![CMS_USER])?;

        // Explicit Nullable
        cm.call(
            "mapField",
            args![array! { "fieldName" => "status", "nullable" => true, "type" => "string" }],
        )?;
        assert_true(cm.call("isNullable", args!["status"])?);

        // Explicit Not Nullable
        cm.call(
            "mapField",
            args![array! { "fieldName" => "username", "nullable" => false, "type" => "string" }],
        )?;
        assert_false(cm.call("isNullable", args!["username"])?);

        // Implicit Not Nullable
        cm.call(
            "mapField",
            args![array! { "fieldName" => "name", "type" => "string" }],
        )?;
        assert_false(cm.call("isNullable", args!["name"])?);
        Ok(())
    });
}

#[test]
fn testFieldTypeFromReflection() {
    run(&TEST, "testFieldTypeFromReflection", |_| {
        let cm = new(CLASS_METADATA, args![USER_TYPED])?;

        // String
        cm.call("mapField", args![array! { "fieldName" => "username" }])?;
        assert_equals(TYPE_STRING, cm.call("getTypeOfField", args!["username"])?);

        // DateTime object
        cm.call("mapField", args![array! { "fieldName" => "dateTime" }])?;
        assert_equals(TYPE_DATE, cm.call("getTypeOfField", args!["dateTime"])?);

        // DateTimeImmutable object
        cm.call(
            "mapField",
            args![array! { "fieldName" => "dateTimeImmutable" }],
        )?;
        assert_equals(
            TYPE_DATE_IMMUTABLE,
            cm.call("getTypeOfField", args!["dateTimeImmutable"])?,
        );

        // array as hash
        cm.call("mapField", args![array! { "fieldName" => "array" }])?;
        assert_equals(TYPE_HASH, cm.call("getTypeOfField", args!["array"])?);

        // bool
        cm.call("mapField", args![array! { "fieldName" => "boolean" }])?;
        assert_equals(TYPE_BOOL, cm.call("getTypeOfField", args!["boolean"])?);

        // float
        cm.call("mapField", args![array! { "fieldName" => "float" }])?;
        assert_equals(TYPE_FLOAT, cm.call("getTypeOfField", args!["float"])?);

        // int
        cm.call("mapField", args![array! { "fieldName" => "int" }])?;
        assert_equals(TYPE_INT, cm.call("getTypeOfField", args!["int"])?);

        cm.call(
            "mapManyEmbedded",
            args![array! { "fieldName" => "embedMany" }],
        )?;
        assert_equals(
            CUSTOM_COLLECTION,
            cm.call("getAssociationCollectionClass", args!["embedMany"])?,
        );

        cm.call(
            "mapManyReference",
            args![array! { "fieldName" => "referenceMany" }],
        )?;
        assert_equals(
            CUSTOM_COLLECTION,
            cm.call("getAssociationCollectionClass", args!["referenceMany"])?,
        );
        Ok(())
    });
}

#[test]
fn testEnumTypeFromReflection() {
    run(&TEST, "testEnumTypeFromReflection", |_| {
        let cm = new(CLASS_METADATA, args![CARD])?;

        cm.call("mapField", args![array! { "fieldName" => "suit" }])?;
        assert_equals(TYPE_STRING, cm.call("getTypeOfField", args!["suit"])?);
        assert_same(SUIT, cm.get("fieldMappings")?.at("suit")?.at("enumType")?);
        assert_false(cm.call("isNullable", args!["suit"])?);

        cm.call("mapField", args![array! { "fieldName" => "suitInt" }])?;
        assert_equals(TYPE_INT, cm.call("getTypeOfField", args!["suitInt"])?);
        assert_same(
            SUIT_INT,
            cm.get("fieldMappings")?.at("suitInt")?.at("enumType")?,
        );
        assert_false(cm.call("isNullable", args!["suitInt"])?);

        cm.call("mapField", args![array! { "fieldName" => "nullableSuit" }])?;
        assert_equals(
            TYPE_STRING,
            cm.call("getTypeOfField", args!["nullableSuit"])?,
        );
        assert_same(
            SUIT,
            cm.get("fieldMappings")?
                .at("nullableSuit")?
                .at("enumType")?,
        );
        assert_false(cm.call("isNullable", args!["nullableSuit"])?);
        Ok(())
    });
}

#[test]
fn testEnumPropertyAccessorSerialization() {
    run(&TEST, "testEnumPropertyAccessorSerialization", |_| {
        let mut cm = new(CLASS_METADATA, args![CARD])?;

        cm.call("mapField", args![array! { "fieldName" => "suit" }])?;
        assert_instance_of(
            ENUM_PROPERTY_ACCESSOR,
            cm.get("propertyAccessors")?.at("suit")?,
        );

        let serialized = serialize(args![cm])?;
        cm = unserialize(args![serialized])?;

        assert_instance_of(
            ENUM_PROPERTY_ACCESSOR,
            cm.get("propertyAccessors")?.at("suit")?,
        );
        Ok(())
    });
}

#[test]
fn testEnumTypeFromReflectionMustBeBacked() {
    run(&TEST, "testEnumTypeFromReflectionMustBeBacked", |_| {
        let cm = new(CLASS_METADATA, args![CARD])?;
        expect_exception(MAPPING_EXCEPTION).message("Attempting to map a non-backed enum Documents\\SuitNonBacked: Documents\\Card::suitNonBacked").thrown_by(|| {
cm.call("mapField", args![array! { "fieldName" => "suitNonBacked" }])?;
Ok(())
})?;
        Ok(())
    });
}

#[test]
fn testEnumTypeMustPointToAnEnum() {
    run(&TEST, "testEnumTypeMustPointToAnEnum", |_| {
        let object = new(ANONYMOUS262, &[])?;

        let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;
        expect_exception(MAPPING_EXCEPTION)
            .message("Attempting to map a non-enum type Documents\\Card as an enum: ")
            .thrown_by(|| {
                cm.call(
                    "mapField",
                    args![array! { "fieldName" => "enum", "enumType" => CARD }],
                )?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testEnumTypeMustPointToABackedEnum() {
    run(&TEST, "testEnumTypeMustPointToABackedEnum", |_| {
        let object = new(ANONYMOUS282, &[])?;

        let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;
        expect_exception(MAPPING_EXCEPTION)
            .message("Attempting to map a non-backed enum Documents\\SuitNonBacked: ")
            .thrown_by(|| {
                cm.call(
                    "mapField",
                    args![array! { "fieldName" => "enum", "enumType" => SUIT_NON_BACKED }],
                )?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testMapAssocationInGlobalNamespace() {
    run(&TEST, "testMapAssocationInGlobalNamespace", |_| {
        let cm = new(CLASS_METADATA, args![DOCTRINE_GLOBAL_ARTICLE])?;
        cm.call(
            "mapManyEmbedded",
            args![array! { "fieldName" => "author", "targetDocument" => DOCTRINE_GLOBAL_USER }],
        )?;

        assert_equals(
            DOCTRINE_GLOBAL_USER,
            cm.get("fieldMappings")?
                .at("author")?
                .at("targetDocument")?,
        );
        Ok(())
    });
}

#[test]
fn testMapManyToManyJoinTableDefaults() {
    run(&TEST, "testMapManyToManyJoinTableDefaults", |_| {
        let cm = new(CLASS_METADATA, args![CMS_USER])?;
        cm.call(
            "mapManyEmbedded",
            args![array! { "fieldName" => "groups", "targetDocument" => CMS_GROUP }],
        )?;

        let assoc = cm.get("fieldMappings")?.at("groups")?;
        assert_is_array(&assoc);
        Ok(())
    });
}

#[test]
fn testGetAssociationTargetClassWithoutTargetDocument() {
    run(
        &TEST,
        "testGetAssociationTargetClassWithoutTargetDocument",
        |_| {
            let cm = new(CLASS_METADATA, args![CMS_USER])?;
            cm.call(
                "mapManyEmbedded",
                args![array! { "fieldName" => "groups", "targetDocument" => Value::Null }],
            )?;

            assert_null(cm.call("getAssociationTargetClass", args!["groups"])?);
            Ok(())
        },
    );
}

#[test]
fn testSetDiscriminatorMapInGlobalNamespace() {
    run(&TEST, "testSetDiscriminatorMapInGlobalNamespace", |_| {
        let cm = new(CLASS_METADATA, args![DOCTRINE_GLOBAL_USER])?;
        cm.call(
            "setDiscriminatorMap",
            args![array! { "descr" => DOCTRINE_GLOBAL_ARTICLE, "foo" => DOCTRINE_GLOBAL_USER }],
        )?;

        assert_equals(
            DOCTRINE_GLOBAL_ARTICLE,
            cm.get("discriminatorMap")?.at("descr")?,
        );
        assert_equals(DOCTRINE_GLOBAL_USER, cm.get("discriminatorMap")?.at("foo")?);
        Ok(())
    });
}

#[test]
fn testSetSubClassesInGlobalNamespace() {
    run(&TEST, "testSetSubClassesInGlobalNamespace", |_| {
        let cm = new(CLASS_METADATA, args![DOCTRINE_GLOBAL_USER])?;
        cm.call("setSubclasses", args![array![DOCTRINE_GLOBAL_ARTICLE]])?;

        assert_equals(DOCTRINE_GLOBAL_ARTICLE, cm.get("subClasses")?.at(0)?);
        Ok(())
    });
}

#[test]
fn testDuplicateFieldMapping() {
    run(&TEST, "testDuplicateFieldMapping", |_| {
        let cm = new(CLASS_METADATA, args![CMS_USER])?;
        let a1 = array! { "reference" => true, "type" => "many", "fieldName" => "name", "targetDocument" => STD_CLASS };
        let a2 = array! { "type" => "string", "fieldName" => "name" };

        cm.call("mapField", args![a1])?;
        cm.call("mapField", args![a2])?;

        assert_equals("string", cm.get("fieldMappings")?.at("name")?.at("type")?);
        Ok(())
    });
}

#[test]
fn testDuplicateColumnNameDiscriminatorColumnThrowsMappingException() {
    run(
        &TEST,
        "testDuplicateColumnNameDiscriminatorColumnThrowsMappingException",
        |_| {
            let cm = new(CLASS_METADATA, args![CMS_USER])?;
            cm.call(
                "mapField",
                args![array! { "fieldName" => "name", "type" => TYPE_STRING }],
            )?;
            expect_exception(MAPPING_EXCEPTION).thrown_by(|| {
                cm.call("setDiscriminatorField", args!["name"])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testDuplicateFieldNameDiscriminatorColumn2ThrowsMappingException() {
    run(
        &TEST,
        "testDuplicateFieldNameDiscriminatorColumn2ThrowsMappingException",
        |_| {
            let cm = new(CLASS_METADATA, args![CMS_USER])?;
            cm.call("setDiscriminatorField", args!["name"])?;
            expect_exception(MAPPING_EXCEPTION).thrown_by(|| {
                cm.call(
                    "mapField",
                    args![array! { "fieldName" => "name", "type" => TYPE_STRING }],
                )?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testDuplicateFieldAndAssocationMapping1() {
    run(&TEST, "testDuplicateFieldAndAssocationMapping1", |_| {
        let cm = new(CLASS_METADATA, args![CMS_USER])?;
        cm.call(
            "mapField",
            args![array! { "fieldName" => "name", "type" => TYPE_STRING }],
        )?;
        cm.call(
            "mapOneEmbedded",
            args![array! { "fieldName" => "name", "targetDocument" => CMS_USER }],
        )?;

        assert_equals("one", cm.get("fieldMappings")?.at("name")?.at("type")?);
        Ok(())
    });
}

#[test]
fn testDuplicateFieldAndAssocationMapping2() {
    run(&TEST, "testDuplicateFieldAndAssocationMapping2", |_| {
        let cm = new(CLASS_METADATA, args![CMS_USER])?;
        cm.call(
            "mapOneEmbedded",
            args![array! { "fieldName" => "name", "targetDocument" => CMS_USER }],
        )?;
        cm.call(
            "mapField",
            args![array! { "fieldName" => "name", "type" => "string" }],
        )?;

        assert_equals("string", cm.get("fieldMappings")?.at("name")?.at("type")?);
        Ok(())
    });
}

#[test]
fn testMapNotExistingFieldThrowsException() {
    run(&TEST, "testMapNotExistingFieldThrowsException", |_| {
        let cm = new(CLASS_METADATA, args![CMS_USER])?;
        expect_exception(REFLECTION_EXCEPTION).thrown_by(|| {
            cm.call(
                "mapField",
                args![array! { "fieldName" => "namee", "type" => "string" }],
            )?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testEmbeddedDocumentWithDiscriminator() {
    run_with(
        &TEST,
        "testEmbeddedDocumentWithDiscriminator",
        &[dataProviderMetadataClasses],
        |_, a| {
            let mut cm = param(a, 0);
            cm.call("setDiscriminatorField", args!["discriminator"])?;
            cm.call("setDiscriminatorValue", args!["discriminatorValue"])?;

            let serialized = serialize(args![cm])?;
            cm = unserialize(args![serialized])?;

            assert_same("discriminator", cm.get("discriminatorField")?);
            assert_same("discriminatorValue", cm.get("discriminatorValue")?);
            Ok(())
        },
    );
}

fn dataProviderMetadataClasses(_: &Case, _: &[Value]) -> R {
    let document = new(CLASS_METADATA, args![CMS_USER])?;

    let embedded_document = new(CLASS_METADATA, args![CMS_USER])?;
    embedded_document.set("isEmbeddedDocument", true)?;

    let mapped_superclass = new(CLASS_METADATA, args![CMS_USER])?;
    mapped_superclass.set("isMappedSuperclass", true)?;

    Ok(
        array! { "document" => array![document], "mappedSuperclass" => array![mapped_superclass], "embeddedDocument" => array![embedded_document] },
    )
}

#[test]
fn testDefaultDiscriminatorField() {
    run(&TEST, "testDefaultDiscriminatorField", |_| {
        let object = new(ANONYMOUS449, &[])?;

        let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;

        cm.call(
            "mapField",
            args![array! { "fieldName" => "assoc", "reference" => true, "type" => "one" }],
        )?;

        cm.call("mapField", args![array! { "fieldName" => "assocWithTargetDocument", "reference" => true, "type" => "one", "targetDocument" => STD_CLASS }])?;

        cm.call("mapField", args![array! { "fieldName" => "assocWithDiscriminatorField", "reference" => true, "type" => "one", "discriminatorField" => "type" }])?;

        let mut mapping = cm.call("getFieldMapping", args!["assoc"])?;

        assert_equals(
            CLASS_METADATA_DEFAULT_DISCRIMINATOR_FIELD,
            mapping.at("discriminatorField")?,
        );

        mapping = cm.call("getFieldMapping", args!["assocWithTargetDocument"])?;

        assert_array_not_has_key("discriminatorField", &mapping);

        mapping = cm.call("getFieldMapping", args!["assocWithDiscriminatorField"])?;

        assert_equals("type", mapping.at("discriminatorField")?);
        Ok(())
    });
}

#[test]
fn testGetFieldValue() {
    run(&TEST, "testGetFieldValue", |this| {
        let document = new(ALBUM, args!["ten"])?;
        let metadata = this.dm().call("getClassMetadata", args![ALBUM])?;

        assert_equals(
            document.call("getName", &[])?,
            metadata.call("getFieldValue", args![document, "name"])?,
        );
        Ok(())
    });
}

#[test]
fn testGetFieldValueInitializesProxy() {
    run(&TEST, "testGetFieldValueInitializesProxy", |this| {
        let document = new(ALBUM, args!["ten"])?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let proxy = this
            .dm()
            .call("getReference", args![ALBUM, document.call("getId", &[])?])?;
        let metadata = this.dm().call("getClassMetadata", args![ALBUM])?;

        assert_equals(
            document.call("getName", &[])?,
            metadata.call("getFieldValue", args![proxy, "name"])?,
        );
        assert_true(base::isLazyObject(this, args![proxy])?);
        assert_false(this.uow().call("isUninitializedObject", args![proxy])?);
        Ok(())
    });
}

#[test]
fn testGetFieldValueOfIdentifierDoesNotInitializeProxy() {
    run(
        &TEST,
        "testGetFieldValueOfIdentifierDoesNotInitializeProxy",
        |this| {
            let document = new(ALBUM, args!["ten"])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let proxy = this
                .dm()
                .call("getReference", args![ALBUM, document.call("getId", &[])?])?;
            let metadata = this.dm().call("getClassMetadata", args![ALBUM])?;

            assert_equals(
                document.call("getId", &[])?,
                metadata.call("getFieldValue", args![proxy, "id"])?,
            );
            assert_true(base::isLazyObject(this, args![proxy])?);
            assert_true(this.uow().call("isUninitializedObject", args![proxy])?);
            Ok(())
        },
    );
}

#[test]
fn testSetFieldValue() {
    run(&TEST, "testSetFieldValue", |this| {
        let document = new(ALBUM, args!["ten"])?;
        let metadata = this.dm().call("getClassMetadata", args![ALBUM])?;

        metadata.call("setFieldValue", args![document, "name", "nevermind"])?;

        assert_equals("nevermind", document.call("getName", &[])?);
        Ok(())
    });
}

#[test]
fn testSetFieldValueWithProxy() {
    run(&TEST, "testSetFieldValueWithProxy", |this| {
        let document = new(ALBUM, args!["ten"])?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let mut proxy = this
            .dm()
            .call("getReference", args![ALBUM, document.call("getId", &[])?])?;
        assert_true(base::isLazyObject(this, args![proxy])?);

        let metadata = this.dm().call("getClassMetadata", args![ALBUM])?;
        metadata.call("setFieldValue", args![proxy, "name", "nevermind"])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        proxy = this
            .dm()
            .call("getReference", args![ALBUM, document.call("getId", &[])?])?;
        assert_true(base::isLazyObject(this, args![proxy])?);
        assert_instance_of(ALBUM, &proxy);

        assert_equals("nevermind", proxy.call("getName", &[])?);
        Ok(())
    });
}

#[test]
fn testSetCustomRepositoryClass() {
    run(&TEST, "testSetCustomRepositoryClass", |_| {
        let cm = new(CLASS_METADATA, args![CLASS_METADATA_TEST])?;

        cm.call("setCustomRepositoryClass", args![REPOSITORY])?;

        assert_equals(REPOSITORY, cm.get("customRepositoryClassName")?);

        cm.call(
            "setCustomRepositoryClass",
            args![TEST_CUSTOM_REPOSITORY_CLASS],
        )?;

        assert_equals(
            TEST_CUSTOM_REPOSITORY_CLASS,
            cm.get("customRepositoryClassName")?,
        );
        Ok(())
    });
}

#[test]
fn testEmbeddedAssociationsAlwaysCascade() {
    run(&TEST, "testEmbeddedAssociationsAlwaysCascade", |this| {
        let class_value = this.dm().call(
            "getClassMetadata",
            args![EMBEDDED_ASSOCIATIONS_CASCADE_TEST],
        )?;

        assert_true(
            class_value
                .get("fieldMappings")?
                .at("address")?
                .at("isCascadeRemove")?,
        );
        assert_true(
            class_value
                .get("fieldMappings")?
                .at("address")?
                .at("isCascadePersist")?,
        );
        assert_true(
            class_value
                .get("fieldMappings")?
                .at("address")?
                .at("isCascadeRefresh")?,
        );
        assert_true(
            class_value
                .get("fieldMappings")?
                .at("address")?
                .at("isCascadeMerge")?,
        );
        assert_true(
            class_value
                .get("fieldMappings")?
                .at("address")?
                .at("isCascadeDetach")?,
        );

        assert_true(
            class_value
                .get("fieldMappings")?
                .at("addresses")?
                .at("isCascadeRemove")?,
        );
        assert_true(
            class_value
                .get("fieldMappings")?
                .at("addresses")?
                .at("isCascadePersist")?,
        );
        assert_true(
            class_value
                .get("fieldMappings")?
                .at("addresses")?
                .at("isCascadeRefresh")?,
        );
        assert_true(
            class_value
                .get("fieldMappings")?
                .at("addresses")?
                .at("isCascadeMerge")?,
        );
        assert_true(
            class_value
                .get("fieldMappings")?
                .at("addresses")?
                .at("isCascadeDetach")?,
        );
        Ok(())
    });
}

#[test]
fn testEmbedWithCascadeThrowsMappingException() {
    run(&TEST, "testEmbedWithCascadeThrowsMappingException", |_| {
        let class_value = new(CLASS_METADATA, args![EMBED_WITH_CASCADE_TEST])?;
        expect_exception(MAPPING_EXCEPTION).message("Cascade on Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\EmbedWithCascadeTest::address is not allowed.").thrown_by(|| {
class_value.call("mapOneEmbedded", args![array! { "fieldName" => "address", "targetDocument" => ADDRESS, "cascade" => "all" }])?;
Ok(())
})?;
        Ok(())
    });
}

#[test]
fn testInvokeLifecycleCallbacksShouldRequireInstanceOfClass() {
    run(
        &TEST,
        "testInvokeLifecycleCallbacksShouldRequireInstanceOfClass",
        |this| {
            let class_value = this.dm().call("getClassMetadata", args![USER])?;
            let document = new(STD_CLASS, &[])?;

            assert_instance_of(STD_CLASS, &document);
            expect_exception(INVALID_ARGUMENT_EXCEPTION)
                .message(r#"Expected document class "Documents\User"; found: "stdClass""#)
                .thrown_by(|| {
                    class_value.call(
                        "invokeLifecycleCallbacks",
                        args![EVENTS_PREPERSIST, document],
                    )?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testInvokeLifecycleCallbacksAllowsInstanceOfClass() {
    run(
        &TEST,
        "testInvokeLifecycleCallbacksAllowsInstanceOfClass",
        |this| {
            let class_value = this.dm().call("getClassMetadata", args![USER])?;
            let document = new(SPECIAL_USER, &[])?;

            assert_instance_of(SPECIAL_USER, &document);

            class_value.call(
                "invokeLifecycleCallbacks",
                args![EVENTS_PREPERSIST, document],
            )?;
            Ok(())
        },
    );
}

#[test]
fn testInvokeLifecycleCallbacksShouldAllowProxyOfExactClass() {
    run(
        &TEST,
        "testInvokeLifecycleCallbacksShouldAllowProxyOfExactClass",
        |this| {
            let document = new(USER, &[])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let class_value = this.dm().call("getClassMetadata", args![USER])?;
            let proxy = this
                .dm()
                .call("getReference", args![USER, document.call("getId", &[])?])?;

            assert_instance_of(USER, &proxy);

            class_value.call("invokeLifecycleCallbacks", args![EVENTS_PREPERSIST, proxy])?;
            Ok(())
        },
    );
}

#[test]
fn testSimpleReferenceRequiresTargetDocument() {
    run(&TEST, "testSimpleReferenceRequiresTargetDocument", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        expect_exception(MAPPING_EXCEPTION).message("Target document must be specified for identifier reference: stdClass::assoc").thrown_by(|| {
cm.call("mapField", args![array! { "fieldName" => "assoc", "reference" => true, "type" => "one", "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_ID }])?;
Ok(())
})?;
        Ok(())
    });
}

#[test]
fn testSimpleAsStringReferenceRequiresTargetDocument() {
    run(
        &TEST,
        "testSimpleAsStringReferenceRequiresTargetDocument",
        |_| {
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            expect_exception(MAPPING_EXCEPTION).message("Target document must be specified for identifier reference: stdClass::assoc").thrown_by(|| {
cm.call("mapField", args![array! { "fieldName" => "assoc", "reference" => true, "type" => "one", "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_ID }])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testRepositoryMethodCanNotBeCombinedWithSkipLimitAndSort() {
    run_with(
        &TEST,
        "testRepositoryMethodCanNotBeCombinedWithSkipLimitAndSort",
        &[provideRepositoryMethodCanNotBeCombinedWithSkipLimitAndSort],
        |_, a| {
            let prop = param(a, 0);
            let value = param(a, 1);
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            expect_exception(MAPPING_EXCEPTION).message(format!("'repositoryMethod' used on 'assoc' in class 'stdClass' can not be combined with skip, limit or sort.")).thrown_by(|| {
cm.call("mapField", args![array! { "fieldName" => "assoc", "reference" => true, "type" => "many", "targetDocument" => "stdClass", "repositoryMethod" => "fetch", prop => value }])?;
Ok(())
})?;
            Ok(())
        },
    );
}

fn provideRepositoryMethodCanNotBeCombinedWithSkipLimitAndSort(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.value(array!["skip", 5]);
    yielded.value(array!["limit", 5]);
    yielded.value(array!["sort", array! { "time" => 1 }]);
    Ok(yielded.finish())
}

#[test]
fn testStoreAsIdReferenceRequiresTargetDocument() {
    run(
        &TEST,
        "testStoreAsIdReferenceRequiresTargetDocument",
        |_| {
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            expect_exception(MAPPING_EXCEPTION).message("Target document must be specified for identifier reference: stdClass::assoc").thrown_by(|| {
cm.call("mapField", args![array! { "fieldName" => "assoc", "reference" => true, "type" => "one", "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_ID }])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testAtomicCollectionUpdateUsageInEmbeddedDocument() {
    run(
        &TEST,
        "testAtomicCollectionUpdateUsageInEmbeddedDocument",
        |_| {
            let object = new(ANONYMOUS731, &[])?;

            let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;
            cm.set("isEmbeddedDocument", true)?;
            expect_exception(MAPPING_EXCEPTION).message("atomicSet collection strategy can be used only in top level document, used in").thrown_by(|| {
cm.call("mapField", args![array! { "fieldName" => "many", "reference" => true, "type" => "many", "strategy" => CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET }])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultStorageStrategyOfEmbeddedDocumentFields() {
    run(
        &TEST,
        "testDefaultStorageStrategyOfEmbeddedDocumentFields",
        |_| {
            let object = new(ANONYMOUS751, &[])?;

            let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;
            cm.set("isEmbeddedDocument", true)?;

            let mapping = cm.call(
                "mapField",
                args![array! { "fieldName" => "many", "type" => "many" }],
            )?;

            assert_equals(COLLECTION_HELPER_DEFAULT_STRATEGY, mapping.at("strategy")?);
            Ok(())
        },
    );
}

#[test]
fn testOwningAndInversedRefsNeedTargetDocument() {
    run_with(
        &TEST,
        "testOwningAndInversedRefsNeedTargetDocument",
        &[provideOwningAndInversedRefsNeedTargetDocument],
        |_, a| {
            let mut config = param(a, 0);
            config = array_merge(args![
                config,
                array! { "fieldName" => "many", "reference" => true, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_ATOMIC_SET }
            ])?;

            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            cm.set("isEmbeddedDocument", true)?;
            expect_exception(MAPPING_EXCEPTION).thrown_by(|| {
                cm.call("mapField", args![config])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

fn provideOwningAndInversedRefsNeedTargetDocument(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![array! { "type" => "one", "mappedBy" => "post" }],
        array![array! { "type" => "one", "inversedBy" => "post" }],
        array![array! { "type" => "many", "mappedBy" => "post" }],
        array![array! { "type" => "many", "inversedBy" => "post" }]
    ])
}

#[test]
fn testAddInheritedAssociationMapping() {
    run(&TEST, "testAddInheritedAssociationMapping", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;

        let mapping = call_static(
            CLASS_METADATA_TEST_UTIL,
            "getFieldMapping",
            args![
                array! { "fieldName" => "assoc", "reference" => true, "type" => "one", "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_ID }
            ],
        )?;

        cm.call("addInheritedAssociationMapping", args![mapping])?;

        let expected = array! { "assoc" => mapping };

        assert_equals(&expected, cm.get("associationMappings")?);
        Ok(())
    });
}

#[test]
fn testIdFieldsTypeMustNotBeOverridden() {
    run(&TEST, "testIdFieldsTypeMustNotBeOverridden", |this| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        cm.call("setIdentifier", args!["id"])?;
        expect_exception(MAPPING_EXCEPTION)
            .message("stdClass::id was declared an identifier and must stay this way.")
            .thrown_by(|| {
                cm.call(
                    "mapField",
                    args![array! { "fieldName" => "id", "type" => "string" }],
                )?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testReferenceManySortMustNotBeUsedWithNonSetCollectionStrategy() {
    run(
        &TEST,
        "testReferenceManySortMustNotBeUsedWithNonSetCollectionStrategy",
        |_| {
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            expect_exception(MAPPING_EXCEPTION).message(format!("ReferenceMany's sort can not be used with addToSet and pushAll strategies, pushAll used in stdClass::ref")).thrown_by(|| {
cm.call("mapField", args![array! { "fieldName" => "ref", "reference" => true, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_PUSH_ALL, "type" => "many", "sort" => array! { "foo" => 1 } }])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testSetShardKeyForClassWithoutInheritance() {
    run(&TEST, "testSetShardKeyForClassWithoutInheritance", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        cm.call("setShardKey", args![array! { "id" => "asc" }])?;

        let shard_key = cm.call("getShardKey", &[])?;

        assert_equals(array! { "id" => 1 }, shard_key.at("keys")?);
        Ok(())
    });
}

#[test]
fn testSetShardKeyForClassWithSingleCollectionInheritance() {
    run(
        &TEST,
        "testSetShardKeyForClassWithSingleCollectionInheritance",
        |_| {
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            cm.set(
                "inheritanceType",
                CLASS_METADATA_INHERITANCE_TYPE_SINGLE_COLLECTION,
            )?;
            cm.call("setShardKey", args![array! { "id" => "asc" }])?;

            let shard_key = cm.call("getShardKey", &[])?;

            assert_equals(array! { "id" => 1 }, shard_key.at("keys")?);
            Ok(())
        },
    );
}

#[test]
fn testSetShardKeyForClassWithSingleCollectionInheritanceWhichAlreadyHasIt() {
    run(
        &TEST,
        "testSetShardKeyForClassWithSingleCollectionInheritanceWhichAlreadyHasIt",
        |_| {
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            cm.call("setShardKey", args![array! { "id" => "asc" }])?;
            cm.set(
                "inheritanceType",
                CLASS_METADATA_INHERITANCE_TYPE_SINGLE_COLLECTION,
            )?;
            expect_exception(MAPPING_EXCEPTION).message("Shard key overriding in subclass is forbidden for single collection inheritance").thrown_by(|| {
cm.call("setShardKey", args![array! { "foo" => "asc" }])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testSetShardKeyForClassWithCollPerClassInheritance() {
    run(
        &TEST,
        "testSetShardKeyForClassWithCollPerClassInheritance",
        |_| {
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            cm.set(
                "inheritanceType",
                CLASS_METADATA_INHERITANCE_TYPE_COLLECTION_PER_CLASS,
            )?;
            cm.call("setShardKey", args![array! { "id" => "asc" }])?;

            let shard_key = cm.call("getShardKey", &[])?;

            assert_equals(array! { "id" => 1 }, shard_key.at("keys")?);
            Ok(())
        },
    );
}

#[test]
fn testIsNotShardedIfThereIsNoShardKey() {
    run(&TEST, "testIsNotShardedIfThereIsNoShardKey", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;

        assert_false(cm.call("isSharded", &[])?);
        Ok(())
    });
}

#[test]
fn testIsShardedIfThereIsAShardKey() {
    run(&TEST, "testIsShardedIfThereIsAShardKey", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        cm.call("setShardKey", args![array! { "id" => "asc" }])?;

        assert_true(cm.call("isSharded", &[])?);
        Ok(())
    });
}

#[test]
fn testEmbeddedDocumentCantHaveShardKey() {
    run(&TEST, "testEmbeddedDocumentCantHaveShardKey", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        cm.set("isEmbeddedDocument", true)?;
        expect_exception(MAPPING_EXCEPTION)
            .message("Embedded document can't have shard key: stdClass")
            .thrown_by(|| {
                cm.call("setShardKey", args![array! { "id" => "asc" }])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testNoIncrementFieldsAllowedInShardKey() {
    run(&TEST, "testNoIncrementFieldsAllowedInShardKey", |_| {
        let object = new(ANONYMOUS909, &[])?;

        let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;
        cm.call("mapField", args![array! { "fieldName" => "inc", "type" => "int", "strategy" => CLASS_METADATA_STORAGE_STRATEGY_INCREMENT }])?;
        expect_exception(MAPPING_EXCEPTION)
            .message("Only fields using the SET strategy can be used in the shard key")
            .thrown_by(|| {
                cm.call("setShardKey", args![array! { "inc" => 1 }])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testNoCollectionsInShardKey() {
    run(&TEST, "testNoCollectionsInShardKey", |_| {
        let object = new(ANONYMOUS927, &[])?;

        let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;
        cm.call(
            "mapField",
            args![array! { "fieldName" => "collection", "type" => "collection" }],
        )?;
        expect_exception(MAPPING_EXCEPTION)
            .message("No multikey indexes are allowed in the shard key")
            .thrown_by(|| {
                cm.call("setShardKey", args![array! { "collection" => 1 }])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testNoEmbedManyInShardKey() {
    run(&TEST, "testNoEmbedManyInShardKey", |_| {
        let object = new(ANONYMOUS944, &[])?;

        let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;
        cm.call(
            "mapManyEmbedded",
            args![array! { "fieldName" => "embedMany" }],
        )?;
        expect_exception(MAPPING_EXCEPTION)
            .message("No multikey indexes are allowed in the shard key")
            .thrown_by(|| {
                cm.call("setShardKey", args![array! { "embedMany" => 1 }])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testNoReferenceManyInShardKey() {
    run(&TEST, "testNoReferenceManyInShardKey", |_| {
        let object = new(ANONYMOUS958, &[])?;

        let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;
        cm.call(
            "mapManyEmbedded",
            args![array! { "fieldName" => "referenceMany" }],
        )?;
        expect_exception(MAPPING_EXCEPTION)
            .message("No multikey indexes are allowed in the shard key")
            .thrown_by(|| {
                cm.call("setShardKey", args![array! { "referenceMany" => 1 }])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testArbitraryFieldInGridFSFileThrowsException() {
    run(
        &TEST,
        "testArbitraryFieldInGridFSFileThrowsException",
        |_| {
            let object = new(ANONYMOUS972, &[])?;

            let cm = new(CLASS_METADATA, args![get_class(args![object])?])?;
            cm.set("isFile", true)?;
            expect_exception(MAPPING_EXCEPTION).message_matches("#^Field 'contentType' in class '.+' is not a valid field for GridFS documents. You should move it to an embedded metadata document.$#").thrown_by(|| {
cm.call("mapField", args![array! { "type" => "string", "fieldName" => "contentType" }])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultValueForValidator() {
    run(&TEST, "testDefaultValueForValidator", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        assert_null(cm.call("getValidator", &[])?);
        Ok(())
    });
}

#[test]
fn testDefaultValueForValidationAction() {
    run(&TEST, "testDefaultValueForValidationAction", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        assert_equals(
            CLASS_METADATA_SCHEMA_VALIDATION_ACTION_ERROR,
            cm.call("getValidationAction", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testDefaultValueForValidationLevel() {
    run(&TEST, "testDefaultValueForValidationLevel", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        assert_equals(
            CLASS_METADATA_SCHEMA_VALIDATION_LEVEL_STRICT,
            cm.call("getValidationLevel", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testEmptySearchIndexDefinition() {
    run(&TEST, "testEmptySearchIndexDefinition", |_| {
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(
                r#"stdClass search index "default" must be dynamic or specify a field mapping"#,
            )
            .thrown_by(|| {
                cm.call("addSearchIndex", args![array! { "mappings" => array![] }])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testSearchIndexDefinition() {
    run_with(
        &TEST,
        "testSearchIndexDefinition",
        &[|_, _| {
            Ok(array![
                array![
                    Value::Null,
                    CLASS_METADATA_DEFAULT_SEARCH_INDEX_NAME,
                    array! { "mappings" => array! { "dynamic" => true } }
                ],
                array![
                    "custom_name",
                    "custom_name",
                    array! { "mappings" => array! { "fields" => array! { "title" => array! { "type" => "string" } } } }
                ]
            ])
        }],
        |_, a| {
            let name = param(a, 0);
            let expected_name = param(a, 1);
            let definition = param(a, 2);
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            cm.call("addSearchIndex", args![definition, name])?;

            assert_same(
                array![
                    array! { "definition" => definition, "name" => expected_name, "type" => "search" }
                ],
                cm.call("getSearchIndexes", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testEmptyVectorSearchIndexDefinition() {
    run_with(
        &TEST,
        "testEmptyVectorSearchIndexDefinition",
        &[|_, _| {
            Ok(array![
                array![array![]],
                array![array! { "fields" => array![] }],
                array![
                    array! { "fields" => array![array! { "type" => "filter", "path" => "foo" }] }
                ]
            ])
        }],
        |_, a| {
            let definition = param(a, 0);
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            expect_exception(MAPPING_EXCEPTION).message(r#"stdClass vector search index "default" must have a "vector" or "autoEmbed" field"#).thrown_by(|| {
cm.call("addSearchIndex", args![definition, "default", "vectorSearch"])?;
Ok(())
})?;
            Ok(())
        },
    );
}

#[test]
fn testVectorSearchIndexDefinition() {
    run(&TEST, "testVectorSearchIndexDefinition", |_| {
        let definition = array! { "fields" => array![array! { "type" => "vector", "path" => "embedding", "numDimensions" => 85, "similarity" => CLASS_METADATA_VECTOR_SIMILARITY_COSINE }, array! { "type" => "filter", "path" => "category" }] };
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        cm.call(
            "addSearchIndex",
            args![definition, "embeddings_index", "vectorSearch"],
        )?;

        assert_same(
            array![
                array! { "definition" => definition, "name" => "embeddings_index", "type" => "vectorSearch" }
            ],
            cm.call("getSearchIndexes", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testAutoEmbedVectorSearchIndexDefinition() {
    run(&TEST, "testAutoEmbedVectorSearchIndexDefinition", |_| {
        let definition = array! { "fields" => array![array! { "type" => "autoEmbed", "path" => "content", "modality" => CLASS_METADATA_VECTOR_AUTOEMBEDDING_MODALITY_TEXT, "model" => "voyage-4" }, array! { "type" => "filter", "path" => "category" }] };
        let cm = new(CLASS_METADATA, args!["stdClass"])?;
        cm.call(
            "addSearchIndex",
            args![definition, "auto_embed_index", "vectorSearch"],
        )?;

        assert_same(
            array![
                array! { "definition" => definition, "name" => "auto_embed_index", "type" => "vectorSearch" }
            ],
            cm.call("getSearchIndexes", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testTimeSeriesMappingOnlyWithTimeField() {
    run(&TEST, "testTimeSeriesMappingOnlyWithTimeField", |this| {
        let metadata = this
            .dm()
            .call("getClassMetadata", args![TIME_SERIES_TEST_DOCUMENT])?;
        metadata.call("markAsTimeSeries", args![new(TIME_SERIES, args!["time"])?])?;

        assert_not_null(metadata.get("timeSeriesOptions")?);
        assert_same("time", metadata.get("timeSeriesOptions")?.get("timeField")?);
        Ok(())
    });
}

#[test]
fn testTimeSeriesMappingWithMissingTimeField() {
    run(&TEST, "testTimeSeriesMappingWithMissingTimeField", |this| {
        let metadata = this
            .dm()
            .call("getClassMetadata", args![TIME_SERIES_TEST_DOCUMENT])?;
        expect_exception_object(call_static(
            MAPPING_EXCEPTION,
            "timeSeriesFieldNotFound",
            args![TIME_SERIES_TEST_DOCUMENT, "foo", "time"],
        )?)
        .thrown_by(|| {
            metadata.call("markAsTimeSeries", args![new(TIME_SERIES, args!["foo"])?])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testTimeSeriesMappingWithMetadataField() {
    run(&TEST, "testTimeSeriesMappingWithMetadataField", |this| {
        let metadata = this
            .dm()
            .call("getClassMetadata", args![TIME_SERIES_TEST_DOCUMENT])?;
        metadata.call(
            "markAsTimeSeries",
            args![new(TIME_SERIES, args!["time", "metadata"])?],
        )?;

        assert_not_null(metadata.get("timeSeriesOptions")?);
        assert_same(
            "metadata",
            metadata.get("timeSeriesOptions")?.get("metaField")?,
        );
        Ok(())
    });
}

#[test]
fn testTimeSeriesMappingWithMissingMetadataField() {
    run(
        &TEST,
        "testTimeSeriesMappingWithMissingMetadataField",
        |this| {
            let metadata = this
                .dm()
                .call("getClassMetadata", args![TIME_SERIES_TEST_DOCUMENT])?;
            expect_exception_object(call_static(
                MAPPING_EXCEPTION,
                "timeSeriesFieldNotFound",
                args![TIME_SERIES_TEST_DOCUMENT, "foo", "metadata"],
            )?)
            .thrown_by(|| {
                metadata.call(
                    "markAsTimeSeries",
                    args![new(TIME_SERIES, args!["time", "foo"])?],
                )?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testTimeSeriesMappingWithExpireAfterSeconds() {
    run(
        &TEST,
        "testTimeSeriesMappingWithExpireAfterSeconds",
        |this| {
            let metadata = this
                .dm()
                .call("getClassMetadata", args![TIME_SERIES_TEST_DOCUMENT])?;
            metadata.call(
                "markAsTimeSeries",
                args![new(
                    TIME_SERIES,
                    args!["time", Value::Null, Value::Null, 10]
                )?],
            )?;

            assert_same(
                10,
                metadata
                    .get("timeSeriesOptions")?
                    .get("expireAfterSeconds")?,
            );
            Ok(())
        },
    );
}

#[test]
fn testTimeSeriesMappingWithGranularityAndBucketMaxSpanSeconds() {
    run(
        &TEST,
        "testTimeSeriesMappingWithGranularityAndBucketMaxSpanSeconds",
        |this| {
            let metadata = this
                .dm()
                .call("getClassMetadata", args![TIME_SERIES_TEST_DOCUMENT])?;
            metadata.call(
                "markAsTimeSeries",
                args![new(
                    TIME_SERIES,
                    args![
                        "time",
                        Value::Null,
                        enum_case(GRANULARITY, "Hours"),
                        Value::Null,
                        15,
                        20
                    ]
                )?],
            )?;

            // We don't throw for invalid settings here, including:
            // - bucketMaxSpanSeconds not being equal to bucketRoundingSeconds
            // - granularity and bucket settings applied together
            assert_same(
                enum_case(GRANULARITY, "Hours"),
                metadata.get("timeSeriesOptions")?.get("granularity")?,
            );
            assert_same(
                15,
                metadata
                    .get("timeSeriesOptions")?
                    .get("bucketMaxSpanSeconds")?,
            );
            assert_same(
                20,
                metadata
                    .get("timeSeriesOptions")?
                    .get("bucketRoundingSeconds")?,
            );
            Ok(())
        },
    );
}

// The mapping drivers write metadata properties directly, so deprecating
// these writes requires a replacement API first. Loading the whole test
// suite mapping must not report a single property write.
#[test]
fn testLoadingAllMetadataDoesNotDeprecatePropertyWrites() {
    run(
        &TEST,
        "testLoadingAllMetadataDoesNotDeprecatePropertyWrites",
        |this| {
            let mut errors = Value::Null;
            {
                let captured = capture_deprecations(
                    &({
                        let this = this.clone();
                        closure(move |_| {
                            let this = &this;
                            this.dm()
                                .call("getMetadataFactory", &[])?
                                .call("getAllMetadata", &[])
                        })
                    }),
                )?;
                errors = captured.1;
                captured.0
            };

            let property_writes = array_filter(args![
                errors,
                closure(|a| {
                    let error_value = param(a, 0);
                    str_contains(args![error_value, "Writing to property"])
                })
            ])?;

            assert_same(array![], array_values(args![property_writes])?);
            Ok(())
        },
    );
}

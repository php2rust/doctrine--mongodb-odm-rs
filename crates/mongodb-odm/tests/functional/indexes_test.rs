//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/IndexesTest.php

use std::sync::Once;

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, EmbedMany, EmbedOne, EmbeddedDocument, Field, Id, Index,
    MappingAttribute,
};

use crate::require_server;
use crate::support::{TestCase, declare, new_object, set, thrown};

macro_rules! class {
    ($name:literal) => {
        concat!("Doctrine\\ODM\\MongoDB\\Tests\\Functional\\", $name)
    };
}

const UNIQUE_ON_FIELD_TEST: &str = class!("UniqueOnFieldTest");
const UNIQUE_ON_DOCUMENT_TEST: &str = class!("UniqueOnDocumentTest");
const INDEXES_ON_DOCUMENT_TEST: &str = class!("IndexesOnDocumentTest");
const PARTIAL_INDEX_ON_DOCUMENT_TEST: &str = class!("PartialIndexOnDocumentTest");
const MULTIPLE_FIELDS_UNIQUE_INDEX_TEST: &str = class!("MultipleFieldsUniqueIndexTest");
const UNIQUE_SPARSE_ON_FIELD_TEST: &str = class!("UniqueSparseOnFieldTest");
const UNIQUE_SPARSE_ON_DOCUMENT_TEST: &str = class!("UniqueSparseOnDocumentTest");
const SPARSE_INDEXES_ON_DOCUMENT_TEST: &str = class!("SparseIndexesOnDocumentTest");
const MULTIPLE_FIELDS_UNIQUE_SPARSE_INDEX_TEST: &str =
    class!("MultipleFieldsUniqueSparseIndexTest");
const MULTIPLE_FIELD_INDEXES: &str = class!("MultipleFieldIndexes");
const DOCUMENT_WITH_EMBEDDED_INDEXES: &str = class!("DocumentWithEmbeddedIndexes");
const DOCUMENT_WITH_DISCRIMINATOR_INDEX: &str = class!("DocumentWithDiscriminatorIndex");
const DOCUMENT_WITH_MULTIPLE_INDEX_ANNOTATIONS: &str =
    class!("DocumentWithMultipleIndexAnnotations");
const EMBEDDED_DOCUMENT_WITH_INDEXES: &str = class!("EmbeddedDocumentWithIndexes");
const EMBEDDED_MANY_DOCUMENT_WITH_INDEXES: &str = class!("EmbeddedManyDocumentWithIndexes");
const YET_ANOTHER_EMBEDDED_DOCUMENT_WITH_INDEX: &str =
    class!("YetAnotherEmbeddedDocumentWithIndex");
const DOCUMENT_WITH_INDEX_IN_DISCRIMINATED_EMBEDS: &str =
    class!("DocumentWithIndexInDiscriminatedEmbeds");
const GEO_INDEX_DOCUMENT: &str = class!("GeoIndexDocument");

const ALL: [&str; 18] = [
    UNIQUE_ON_FIELD_TEST,
    UNIQUE_ON_DOCUMENT_TEST,
    INDEXES_ON_DOCUMENT_TEST,
    PARTIAL_INDEX_ON_DOCUMENT_TEST,
    MULTIPLE_FIELDS_UNIQUE_INDEX_TEST,
    UNIQUE_SPARSE_ON_FIELD_TEST,
    UNIQUE_SPARSE_ON_DOCUMENT_TEST,
    SPARSE_INDEXES_ON_DOCUMENT_TEST,
    MULTIPLE_FIELDS_UNIQUE_SPARSE_INDEX_TEST,
    MULTIPLE_FIELD_INDEXES,
    DOCUMENT_WITH_EMBEDDED_INDEXES,
    DOCUMENT_WITH_DISCRIMINATOR_INDEX,
    DOCUMENT_WITH_MULTIPLE_INDEX_ANNOTATIONS,
    EMBEDDED_DOCUMENT_WITH_INDEXES,
    EMBEDDED_MANY_DOCUMENT_WITH_INDEXES,
    YET_ANOTHER_EMBEDDED_DOCUMENT_WITH_INDEX,
    DOCUMENT_WITH_INDEX_IN_DISCRIMINATED_EMBEDS,
    GEO_INDEX_DOCUMENT,
];

fn string() -> MappingAttribute {
    Field::typed("string").into()
}

/// `#[UniqueIndex(keys: $keys, options: $options)]`.
fn unique_keys(keys: PhpArray, options: PhpArray) -> MappingAttribute {
    MappingAttribute::Index(Index {
        keys,
        options,
        ..Index::unique()
    })
}

/// A document with `id`, `username` and `email`, the class attributes
/// and the `username` and `email` attributes given.
fn user_document(
    class: &str,
    class_attributes: Vec<MappingAttribute>,
    username: Vec<MappingAttribute>,
    email: Vec<MappingAttribute>,
) {
    let mut attributes = ClassAttributes::new(class).class(Document::default());
    for attribute in class_attributes {
        attributes = attributes.class(attribute);
    }
    let mut username_attributes = vec![string()];
    username_attributes.extend(username);
    let mut email_attributes = vec![string()];
    email_attributes.extend(email);
    declare(
        class,
        None,
        &["id", "username", "email"],
        attributes
            .property("id", [Id::default().into()])
            .property("username", username_attributes)
            .property("email", email_attributes),
    );
}

#[expect(clippy::too_many_lines, reason = "the fixtures of the upstream file")]
fn declare_fixtures() {
    let username_asc = || php_array! { "username" => "asc" };
    let sparse = || php_array! { "sparse" => true };
    user_document(
        UNIQUE_ON_FIELD_TEST,
        vec![],
        vec![Index::unique().into()],
        vec![],
    );
    user_document(
        UNIQUE_ON_DOCUMENT_TEST,
        vec![unique_keys(username_asc(), PhpArray::new())],
        vec![],
        vec![],
    );
    user_document(
        INDEXES_ON_DOCUMENT_TEST,
        vec![unique_keys(username_asc(), PhpArray::new())],
        vec![],
        vec![],
    );
    declare(
        PARTIAL_INDEX_ON_DOCUMENT_TEST,
        None,
        &["id", "username", "email", "counter"],
        ClassAttributes::new(PARTIAL_INDEX_ON_DOCUMENT_TEST)
            .class(Document::default())
            .class(MappingAttribute::Index(Index {
                keys: username_asc(),
                partial_filter_expression: php_array! { "counter" => php_array! { "$gt" => 5_i64 } },
                ..Index::unique()
            }))
            .property("id", [Id::default().into()])
            .property("username", [string()])
            .property("email", [string()])
            .property("counter", [Field::typed("int").into()]),
    );
    user_document(
        MULTIPLE_FIELDS_UNIQUE_INDEX_TEST,
        vec![unique_keys(
            php_array! { "username" => "asc", "email" => "asc" },
            PhpArray::new(),
        )],
        vec![],
        vec![],
    );
    user_document(
        UNIQUE_SPARSE_ON_FIELD_TEST,
        vec![],
        vec![MappingAttribute::Index(Index {
            sparse: true,
            ..Index::unique()
        })],
        vec![],
    );
    user_document(
        UNIQUE_SPARSE_ON_DOCUMENT_TEST,
        vec![unique_keys(username_asc(), sparse())],
        vec![],
        vec![],
    );
    user_document(
        SPARSE_INDEXES_ON_DOCUMENT_TEST,
        vec![unique_keys(username_asc(), sparse())],
        vec![],
        vec![],
    );
    user_document(
        MULTIPLE_FIELDS_UNIQUE_SPARSE_INDEX_TEST,
        vec![unique_keys(
            php_array! { "username" => "asc", "email" => "asc" },
            sparse(),
        )],
        vec![],
        vec![],
    );
    user_document(
        MULTIPLE_FIELD_INDEXES,
        vec![],
        vec![MappingAttribute::Index(Index {
            name: Some("test".to_owned()),
            ..Index::unique()
        })],
        vec![MappingAttribute::Index(Index {
            unique: true,
            ..Index::default()
        })],
    );
    declare(
        DOCUMENT_WITH_EMBEDDED_INDEXES,
        None,
        &["id", "name", "embedded", "embeddedSecondary"],
        ClassAttributes::new(DOCUMENT_WITH_EMBEDDED_INDEXES)
            .class(Document::default())
            .property("id", [Id::default().into()])
            .property("name", [string()])
            .property(
                "embedded",
                [EmbedOne::target(EMBEDDED_DOCUMENT_WITH_INDEXES).into()],
            )
            .property(
                "embeddedSecondary",
                [EmbedOne::target(EMBEDDED_DOCUMENT_WITH_INDEXES).into()],
            ),
    );
    declare(
        DOCUMENT_WITH_DISCRIMINATOR_INDEX,
        None,
        &["id"],
        ClassAttributes::new(DOCUMENT_WITH_DISCRIMINATOR_INDEX)
            .class(Document::default())
            .class(MappingAttribute::DiscriminatorField("type".to_owned()))
            .class(MappingAttribute::Index(Index {
                keys: php_array! { "type" => "asc" },
                ..Index::default()
            }))
            .property("id", [Id::default().into()]),
    );
    declare(
        DOCUMENT_WITH_MULTIPLE_INDEX_ANNOTATIONS,
        None,
        &["id", "name"],
        ClassAttributes::new(DOCUMENT_WITH_MULTIPLE_INDEX_ANNOTATIONS)
            .class(Document::default())
            .class(MappingAttribute::Index(Index {
                keys: php_array! { "name" => "asc" },
                ..Index::default()
            }))
            .class(MappingAttribute::Index(Index {
                keys: php_array! { "name" => "desc" },
                ..Index::default()
            }))
            .class(unique_keys(php_array! { "name" => "asc" }, sparse()))
            .property("id", [Id::default().into()])
            .property("name", [string()]),
    );
    declare(
        EMBEDDED_DOCUMENT_WITH_INDEXES,
        None,
        &["name", "embeddedMany"],
        ClassAttributes::new(EMBEDDED_DOCUMENT_WITH_INDEXES)
            .class(EmbeddedDocument)
            .property("name", [string(), Index::default().into()])
            .property(
                "embeddedMany",
                [EmbedMany::target(EMBEDDED_MANY_DOCUMENT_WITH_INDEXES).into()],
            ),
    );
    for (class, field) in [
        (EMBEDDED_MANY_DOCUMENT_WITH_INDEXES, "name"),
        (YET_ANOTHER_EMBEDDED_DOCUMENT_WITH_INDEX, "value"),
    ] {
        declare(
            class,
            None,
            &[field],
            ClassAttributes::new(class)
                .class(EmbeddedDocument)
                .property(field, [string(), Index::default().into()]),
        );
    }
    let mut embedded = EmbedOne::default();
    embedded.0.discriminator_map = Some(php_array! {
        "d1" => EMBEDDED_DOCUMENT_WITH_INDEXES,
        "d2" => YET_ANOTHER_EMBEDDED_DOCUMENT_WITH_INDEX,
    });
    declare(
        DOCUMENT_WITH_INDEX_IN_DISCRIMINATED_EMBEDS,
        None,
        &["id", "embedded"],
        ClassAttributes::new(DOCUMENT_WITH_INDEX_IN_DISCRIMINATED_EMBEDS)
            .class(Document::default())
            .property("id", [Id::default().into()])
            .property("embedded", [embedded.into()]),
    );
    declare(
        GEO_INDEX_DOCUMENT,
        None,
        &["id", "coordinatesWith2DIndex", "coordinatesWithSphereIndex"],
        ClassAttributes::new(GEO_INDEX_DOCUMENT)
            .class(Document::default())
            .class(MappingAttribute::Index(Index {
                keys: php_array! { "coordinatesWith2DIndex" => "2d" },
                ..Index::default()
            }))
            .class(MappingAttribute::Index(Index {
                keys: php_array! { "coordinatesWithSphereIndex" => "2dsphere" },
                ..Index::default()
            }))
            .property("id", [Id::default().into()])
            .property("coordinatesWith2DIndex", [Field::typed("hash").into()])
            .property("coordinatesWithSphereIndex", [Field::typed("hash").into()]),
    );
}

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(declare_fixtures);
    TestCase::new(test, &ALL)
}

/// `$indexes[$i][$part][$key]`, when set.
fn index_value(indexes: &[PhpArray], i: usize, part: &str, key: &str) -> Option<Value> {
    let Some(Value::Array(part)) = indexes[i].get(&Key::from(part)) else {
        return None;
    };
    part.get(&Key::from(key)).cloned().filter(|v| !v.is_null())
}

fn assert_key(indexes: &[PhpArray], i: usize, key: &str, expected: i64) {
    let value = index_value(indexes, i, "keys", key)
        .unwrap_or_else(|| panic!("index {i} has no key {key}"));
    assert!(
        loose_equals(&Value::Int(expected), &value),
        "index {i} key {key}: {value:?}"
    );
}

fn assert_option(indexes: &[PhpArray], i: usize, option: &str) {
    let value = index_value(indexes, i, "options", option)
        .unwrap_or_else(|| panic!("index {i} has no option {option}"));
    assert!(loose_equals(&Value::Bool(true), &value), "{value:?}");
}

/// `uniqueTest($class)`: the third document breaks the unique index.
fn unique_test(t: &TestCase, class: &str) {
    t.dm.get_schema_manager()
        .ensure_document_indexes(class, None, None, false)
        .unwrap();

    let test = new_object(class);
    set(&test, "username", "jwage");
    set(&test, "email", "jonwage@gmail.com");
    t.dm.persist(&test).unwrap();
    t.dm.flush().unwrap();
    t.dm.clear().unwrap();

    let test = new_object(class);
    set(&test, "username", "jwage");
    set(&test, "email", "jonathan.wage@sensio.com");
    t.dm.persist(&test).unwrap();
    let mut result = t.dm.flush();
    if result.is_ok() {
        let test = new_object(class);
        set(&test, "username", "jwage");
        set(&test, "email", "jonathan.wage@sensio.com");
        t.dm.persist(&test).unwrap();
        result = t.dm.flush();
    }

    let (class, message) = thrown(result);
    assert_eq!("MongoDB\\Driver\\Exception\\BulkWriteException", class);
    assert!(message.contains("duplicate key error"), "{message}");
}

#[test]
fn testEmbeddedIndexes() {
    let t = setup("IndexesTest::testEmbeddedIndexes");
    let class =
        t.dm.get_class_metadata(DOCUMENT_WITH_EMBEDDED_INDEXES)
            .unwrap();
    let indexes =
        t.dm.get_schema_manager()
            .get_document_indexes(class.name())
            .unwrap();

    assert_key(&indexes, 0, "embedded.name", 1);
    assert_key(&indexes, 1, "embedded.embeddedMany.name", 1);
    assert_key(&indexes, 2, "embeddedSecondary.name", 1);
    assert_key(&indexes, 3, "embeddedSecondary.embeddedMany.name", 1);
}

#[test]
fn testDiscriminatedEmbeddedIndexes() {
    let t = setup("IndexesTest::testDiscriminatedEmbeddedIndexes");
    let class =
        t.dm.get_class_metadata(DOCUMENT_WITH_INDEX_IN_DISCRIMINATED_EMBEDS)
            .unwrap();
    let indexes =
        t.dm.get_schema_manager()
            .get_document_indexes(class.name())
            .unwrap();

    assert_key(&indexes, 0, "embedded.name", 1);
    assert_key(&indexes, 1, "embedded.embeddedMany.name", 1);
    assert_key(&indexes, 2, "embedded.value", 1);
}

#[test]
fn testDiscriminatorIndexes() {
    let t = setup("IndexesTest::testDiscriminatorIndexes");
    let class =
        t.dm.get_class_metadata(DOCUMENT_WITH_DISCRIMINATOR_INDEX)
            .unwrap();
    let indexes =
        t.dm.get_schema_manager()
            .get_document_indexes(class.name())
            .unwrap();

    assert_key(&indexes, 0, "type", 1);
}

#[test]
fn testMultipleIndexAnnotations() {
    let t = setup("IndexesTest::testMultipleIndexAnnotations");
    let class =
        t.dm.get_class_metadata(DOCUMENT_WITH_MULTIPLE_INDEX_ANNOTATIONS)
            .unwrap();
    let indexes =
        t.dm.get_schema_manager()
            .get_document_indexes(class.name())
            .unwrap();

    assert_eq!(3, indexes.len());

    assert_key(&indexes, 0, "name", 1);
    assert_key(&indexes, 1, "name", -1);
    assert_key(&indexes, 2, "name", 1);
    assert_option(&indexes, 2, "unique");
    assert_option(&indexes, 2, "sparse");
}

#[test]
fn testIndexDefinitions() {
    let t = setup("IndexesTest::testIndexDefinitions");
    let indexes_of = |class: &str| {
        t.dm.get_class_metadata(class)
            .unwrap()
            .read()
            .indexes
            .clone()
    };

    for class in [
        UNIQUE_ON_FIELD_TEST,
        UNIQUE_ON_DOCUMENT_TEST,
        INDEXES_ON_DOCUMENT_TEST,
    ] {
        let indexes = indexes_of(class);
        assert_key(&indexes, 0, "username", 1);
        assert_option(&indexes, 0, "unique");
    }

    let indexes = indexes_of(PARTIAL_INDEX_ON_DOCUMENT_TEST);
    assert_key(&indexes, 0, "username", 1);
    let expression = index_value(&indexes, 0, "options", "partialFilterExpression").unwrap();
    assert!(
        Value::Array(php_array! { "counter" => php_array! { "$gt" => 5_i64 } })
            .identical(&expression),
        "{expression:?}"
    );

    for class in [
        UNIQUE_SPARSE_ON_FIELD_TEST,
        UNIQUE_SPARSE_ON_DOCUMENT_TEST,
        SPARSE_INDEXES_ON_DOCUMENT_TEST,
    ] {
        let indexes = indexes_of(class);
        assert_key(&indexes, 0, "username", 1);
        assert_option(&indexes, 0, "unique");
        assert_option(&indexes, 0, "sparse");
    }

    let indexes = indexes_of(MULTIPLE_FIELDS_UNIQUE_INDEX_TEST);
    assert_key(&indexes, 0, "username", 1);
    assert_key(&indexes, 0, "email", 1);
    assert_option(&indexes, 0, "unique");

    let indexes = indexes_of(MULTIPLE_FIELDS_UNIQUE_SPARSE_INDEX_TEST);
    assert_key(&indexes, 0, "username", 1);
    assert_key(&indexes, 0, "email", 1);
    assert_option(&indexes, 0, "unique");
    assert_option(&indexes, 0, "sparse");

    let indexes = indexes_of(MULTIPLE_FIELD_INDEXES);
    assert_key(&indexes, 0, "username", 1);
    assert_option(&indexes, 0, "unique");
    assert_key(&indexes, 1, "email", 1);
    assert_option(&indexes, 1, "unique");
    assert_eq!(
        Some(Value::from("test")),
        index_value(&indexes, 0, "options", "name")
    );
}

#[test]
fn testUniqueIndexOnField() {
    require_server!();
    let t = setup("IndexesTest::testUniqueIndexOnField");
    unique_test(&t, UNIQUE_ON_FIELD_TEST);
}

#[test]
fn testUniqueIndexOnDocument() {
    require_server!();
    let t = setup("IndexesTest::testUniqueIndexOnDocument");
    unique_test(&t, UNIQUE_ON_DOCUMENT_TEST);
}

#[test]
fn testIndexesOnDocument() {
    require_server!();
    let t = setup("IndexesTest::testIndexesOnDocument");
    unique_test(&t, INDEXES_ON_DOCUMENT_TEST);
}

#[test]
fn testMultipleFieldsUniqueIndexOnDocument() {
    require_server!();
    let t = setup("IndexesTest::testMultipleFieldsUniqueIndexOnDocument");
    unique_test(&t, MULTIPLE_FIELDS_UNIQUE_INDEX_TEST);
}

#[test]
fn testMultipleFieldIndexes() {
    require_server!();
    let t = setup("IndexesTest::testMultipleFieldIndexes");
    unique_test(&t, MULTIPLE_FIELD_INDEXES);
}

#[test]
fn testPartialIndexCreation() {
    require_server!();
    let t = setup("IndexesTest::testPartialIndexCreation");
    let sm = t.dm.get_schema_manager();
    sm.ensure_document_indexes(PARTIAL_INDEX_ON_DOCUMENT_TEST, None, None, false)
        .unwrap();
    let indexes = sm
        .get_document_indexes(PARTIAL_INDEX_ON_DOCUMENT_TEST)
        .unwrap();
    let expression = index_value(&indexes, 0, "options", "partialFilterExpression").unwrap();
    assert!(
        Value::Array(php_array! { "counter" => php_array! { "$gt" => 5_i64 } })
            .identical(&expression),
        "{expression:?}"
    );
    assert_eq!(
        Some(Value::Bool(true)),
        index_value(&indexes, 0, "options", "unique")
    );
}

#[test]
fn testGeoIndexCreation() {
    require_server!();
    let t = setup("IndexesTest::testGeoIndexCreation");
    let sm = t.dm.get_schema_manager();
    sm.ensure_document_indexes(GEO_INDEX_DOCUMENT, None, None, false)
        .unwrap();
    let indexes = sm.get_document_indexes(GEO_INDEX_DOCUMENT).unwrap();
    assert!(
        Value::Array(php_array! { "coordinatesWith2DIndex" => "2d" })
            .identical(indexes[0].get(&Key::from("keys")).unwrap())
    );
    assert!(
        Value::Array(php_array! { "coordinatesWithSphereIndex" => "2dsphere" })
            .identical(indexes[1].get(&Key::from("keys")).unwrap())
    );
}

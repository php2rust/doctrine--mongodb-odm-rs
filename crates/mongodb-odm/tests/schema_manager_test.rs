//! Upstream: doctrine/mongodb-odm tests/Tests/SchemaManagerTest.php
//!
//! Upstream mocks the client, the databases and the collections in the
//! other rows, which are pending; the tests without the `test` prefix run
//! the same calls against a server and read what is in the database.

use std::collections::BTreeSet;
use std::sync::Once;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, Index,
};
use php2rs_doctrine_mongodb_odm::schema_manager::SchemaManager;
use php2rs_mongodb_mongodb::model::IndexInfo;

use crate::documents::{
    self, CMS_ARTICLE, CMS_COMMENT, COMMENT, GROUP, PROJECT, SIMPLE_REFERENCE_USER, SUB_PROJECT,
    USER, new_group,
};
use crate::require_server;
use crate::support::{TestCase, declare, thrown};

/// A data set: its name, the expected result, the MongoDB index and the
/// document index.
type Case = (&'static str, bool, PhpArray, PhpArray);

/// `$array + $defaults`.
fn with_defaults(mut array: PhpArray, defaults: &PhpArray) -> PhpArray {
    for (key, value) in defaults.iter() {
        if !array.contains_key(key) {
            array.insert(key.clone(), value.clone());
        }
    }
    array
}

fn assert_equivalent(cases: Vec<Case>, mongo_defaults: &PhpArray, document_defaults: &PhpArray) {
    for (case, expected, mongo_index, document_index) in cases {
        let mongo_index = IndexInfo::new(with_defaults(mongo_index, mongo_defaults));
        let document_index = with_defaults(document_index, document_defaults);
        assert_eq!(
            expected,
            SchemaManager::is_mongo_index_equivalent_to_document_index(
                &mongo_index,
                &document_index
            ),
            "{case}"
        );
    }
}

/// `['options' => $options]`.
fn options(options: PhpArray) -> PhpArray {
    php_array! { "options" => options }
}

/// `['keys' => $keys]`.
fn keys(keys: PhpArray) -> PhpArray {
    php_array! { "keys" => keys }
}

/// `['key' => $keys]`.
fn key(keys: PhpArray) -> PhpArray {
    php_array! { "key" => keys }
}

fn key_cases() -> Vec<Case> {
    vec![
        (
            "keysSame",
            true,
            key(php_array! { "foo" => 1_i64 }),
            keys(php_array! { "foo" => 1_i64 }),
        ),
        (
            "keysSameButNumericTypesDiffer",
            true,
            key(php_array! { "foo" => 1.0_f64 }),
            keys(php_array! { "foo" => 1_i64 }),
        ),
        (
            "keysDiffer",
            false,
            key(php_array! { "foo" => 1_i64 }),
            keys(php_array! { "foo" => -1_i64 }),
        ),
        (
            "compoundIndexKeysSame",
            true,
            key(php_array! { "foo" => 1_i64, "baz" => 1_i64 }),
            keys(php_array! { "foo" => 1_i64, "baz" => 1_i64 }),
        ),
        (
            "compoundIndexKeysSameDifferentOrder",
            false,
            key(php_array! { "foo" => 1_i64, "baz" => 1_i64 }),
            keys(php_array! { "baz" => 1_i64, "foo" => 1_i64 }),
        ),
        (
            "textIndex",
            false,
            PhpArray::new(),
            keys(php_array! { "foo" => "text", "bar" => "text" }),
        ),
    ]
}

/// `sparse` and `unique`: the cases only in one index and in both.
fn flag_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (option, names) in [
        (
            "sparse",
            [
                "sparseOnlyInMongoIndex",
                "sparseOnlyInDocumentIndex",
                "sparseInBothIndexes",
            ],
        ),
        (
            "unique",
            [
                "uniqueOnlyInMongoIndex",
                "uniqueOnlyInDocumentIndex",
                "uniqueInBothIndexes",
            ],
        ),
    ] {
        let on = || php_array! { option => true };
        cases.extend([
            (names[0], false, on(), PhpArray::new()),
            (names[1], false, PhpArray::new(), options(on())),
            (names[2], true, on(), options(on())),
        ]);
    }
    cases
}

/// `bits`, `max` and `min`.
fn geospatial_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (option, names) in [
        (
            "bits",
            [
                "bitsOnlyInMongoIndex",
                "bitsOnlyInDocumentIndex",
                "bitsInBothIndexesMismatch",
                "bitsInBothIndexes",
            ],
        ),
        (
            "max",
            [
                "maxOnlyInMongoIndex",
                "maxOnlyInDocumentIndex",
                "maxInBothIndexesMismatch",
                "maxInBothIndexes",
            ],
        ),
        (
            "min",
            [
                "minOnlyInMongoIndex",
                "minOnlyInDocumentIndex",
                "minInBothIndexesMismatch",
                "minInBothIndexes",
            ],
        ),
    ] {
        let of = |value: i64| php_array! { option => value };
        cases.extend([
            (names[0], false, of(5), PhpArray::new()),
            (names[1], false, PhpArray::new(), options(of(5))),
            (names[2], false, of(3), options(of(5))),
            (names[3], true, of(5), options(of(5))),
        ]);
    }
    cases
}

fn other_option_cases() -> Vec<Case> {
    let filter = |value: i64| {
        php_array! { "partialFilterExpression" => php_array! { "foo" => value } }
    };
    let background = |value: bool| php_array! { "background" => value };
    vec![
        (
            "partialFilterExpressionOnlyInMongoIndex",
            false,
            filter(5),
            PhpArray::new(),
        ),
        (
            "partialFilterExpressionOnlyInDocumentIndex",
            false,
            PhpArray::new(),
            options(filter(5)),
        ),
        (
            "partialFilterExpressionOnlyInBothIndexesMismatch",
            false,
            filter(3),
            options(filter(5)),
        ),
        (
            "partialFilterExpressionOnlyInBothIndexes",
            true,
            filter(5),
            options(filter(5)),
        ),
        (
            "partialFilterExpressionEmptyInOneIndexIsSame",
            true,
            php_array! { "partialFilterExpression" => PhpArray::new() },
            PhpArray::new(),
        ),
        (
            "geoHaystackOptionsDifferent",
            false,
            PhpArray::new(),
            options(php_array! { "bucketSize" => 16_i64 }),
        ),
        (
            "indexNameAutogenerated",
            true,
            php_array! { "name" => "foo_1_bar_1" },
            PhpArray::new(),
        ),
        (
            "backgroundOptionOnlyInMongoIndex",
            true,
            background(false),
            PhpArray::new(),
        ),
        (
            "backgroundOptionOnlyInDocumentIndex",
            true,
            PhpArray::new(),
            options(background(false)),
        ),
        (
            "backgroundOptionOnlyInBothIndexesMismatch",
            true,
            background(false),
            options(background(true)),
        ),
        (
            "backgroundOptionOnlyInBothIndexesSame",
            true,
            background(true),
            options(background(true)),
        ),
        (
            "2dsphereIndexVersionOptionsDifferent",
            true,
            php_array! { "2dsphereIndexVersion" => 3_i64 },
            PhpArray::new(),
        ),
    ]
}

#[test]
fn testIsMongoIndexEquivalentToDocumentIndex() {
    let cases: Vec<Case> = [
        key_cases(),
        flag_cases(),
        geospatial_cases(),
        other_option_cases(),
    ]
    .concat();
    assert_eq!(36, cases.len(), "upstream's data sets");
    let default_keys = || php_array! { "foo" => 1_i64, "bar" => -1_i64 };
    assert_equivalent(
        cases,
        &key(default_keys()),
        &php_array! { "keys" => default_keys(), "options" => PhpArray::new() },
    );
}

/// `['a' => $a, 'b' => 'text', 'c' => 'text', 'd' => 1]` with the weights
/// `$b` and 2.
fn compound_text_index(a: i64, b: i64) -> PhpArray {
    php_array! {
        "keys" => php_array! { "a" => a, "b" => "text", "c" => "text", "d" => 1_i64 },
        "options" => php_array! { "weights" => php_array! { "b" => b, "c" => 2_i64 } },
    }
}

fn text_key_cases() -> Vec<Case> {
    let text = |a: &str, b: &str| {
        let mut fields = PhpArray::new();
        fields.insert(a, Value::from("text"));
        fields.insert(b, Value::from("text"));
        keys(fields)
    };
    let weights = || php_array! { "b" => 1_i64, "c" => 2_i64 };
    let mongo = |a: i64| {
        php_array! {
            "key" => php_array! { "a" => a, "_fts" => "text", "_ftsx" => 1_i64, "d" => 1_i64 },
            "weights" => weights(),
        }
    };
    let mongo_other_order = php_array! {
        "key" => php_array! { "_fts" => "text", "_ftsx" => 1_i64, "a" => -1_i64, "d" => 1_i64 },
        "weights" => weights(),
    };
    vec![
        ("keysSame", true, PhpArray::new(), text("foo", "bar")),
        (
            "keysSameWithDifferentOrder",
            true,
            PhpArray::new(),
            text("bar", "foo"),
        ),
        ("keysDiffer", false, PhpArray::new(), text("x", "y")),
        (
            "compoundIndexKeysSameAndWeightsSame",
            true,
            mongo(-1),
            compound_text_index(-1, 1),
        ),
        (
            "compoundIndexKeysDifferentOrder",
            false,
            mongo_other_order,
            compound_text_index(-1, 1),
        ),
        (
            "compoundIndexKeysSameAndWeightsDiffer",
            false,
            mongo(-1),
            compound_text_index(-1, 3),
        ),
        (
            "compoundIndexKeysDifferAndWeightsSame",
            false,
            mongo(1),
            compound_text_index(-1, 1),
        ),
    ]
}

fn text_option_cases() -> Vec<Case> {
    let option = |name: &str, value: Value| {
        let mut array = PhpArray::new();
        array.insert(name, value);
        options(array)
    };
    let two_weights = || {
        php_array! { "weights" => php_array! { "a" => 1_i64, "b" => 2_i64 } }
    };
    let two_fields = || php_array! { "a" => "text", "b" => "text" };
    vec![
        (
            "weightsSame",
            true,
            two_weights(),
            php_array! { "keys" => two_fields(), "options" => two_weights() },
        ),
        (
            "weightsSameAfterSorting",
            true,
            php_array! { "weights" => php_array! { "a" => 1_i64, "c" => 3_i64, "b" => 2_i64 } },
            php_array! {
                "keys" => php_array! { "a" => "text", "b" => "text", "c" => "text" },
                "options" => php_array! {
                    "weights" => php_array! { "c" => 3_i64, "a" => 1_i64, "b" => 2_i64 },
                },
            },
        ),
        (
            "weightsSameButNumericTypesDiffer",
            true,
            two_weights(),
            php_array! {
                "keys" => two_fields(),
                "options" => php_array! {
                    "weights" => php_array! { "a" => 1.0_f64, "b" => 2.0_f64 },
                },
            },
        ),
        (
            "defaultLanguageSame",
            true,
            PhpArray::new(),
            option("default_language", Value::from("english")),
        ),
        (
            "defaultLanguageMismatch",
            false,
            PhpArray::new(),
            option("default_language", Value::from("german")),
        ),
        (
            "languageOverrideSame",
            true,
            PhpArray::new(),
            option("language_override", Value::from("language")),
        ),
        (
            "languageOverrideMismatch",
            false,
            PhpArray::new(),
            option("language_override", Value::from("idioma")),
        ),
        (
            "textIndexVersionSame",
            true,
            PhpArray::new(),
            option("textIndexVersion", Value::Int(3)),
        ),
        (
            "textIndexVersionMismatch",
            false,
            PhpArray::new(),
            option("textIndexVersion", Value::Int(2)),
        ),
    ]
}

#[test]
fn testIsMongoIndexEquivalentToDocumentIndexWithTextIndexes() {
    let cases: Vec<Case> = [text_key_cases(), text_option_cases()].concat();
    assert_eq!(16, cases.len(), "upstream's data sets");
    assert_equivalent(
        cases,
        &php_array! {
            "key" => php_array! { "_fts" => "text", "_ftsx" => 1_i64 },
            "weights" => php_array! { "bar" => 1_i64, "foo" => 1_i64 },
            "default_language" => "english",
            "language_override" => "language",
            "textIndexVersion" => 3_i64,
        },
        &php_array! {
            "keys" => php_array! { "foo" => "text", "bar" => "text" },
            "options" => PhpArray::new(),
        },
    );
}

const CAPPED: &str = "Php2Rust\\Schema\\Capped";
const OTHER_DATABASE: &str = "Php2Rust\\Schema\\OtherDatabase";
const OTHER_DATABASE_NAME: &str = "odm_schema_other_database";
const UNIQUE: &str = "Php2Rust\\Schema\\Unique";

fn setup(test: &str, classes: &[&str]) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let with_name = |class: &str, document: Document, name: Vec<_>| {
            declare(
                class,
                None,
                &["id", "name"],
                ClassAttributes::new(class)
                    .class(document)
                    .property("id", [Id::default().into()])
                    .property("name", name),
            );
        };
        with_name(
            CAPPED,
            Document {
                collection: Value::Array(php_array! {
                    "name" => "capped",
                    "capped" => true,
                    "size" => 1_048_576_i64,
                    "max" => 32_i64,
                }),
                ..Document::default()
            },
            vec![Field::typed("string").into()],
        );
        with_name(
            OTHER_DATABASE,
            Document {
                db: Some(OTHER_DATABASE_NAME.to_owned()),
                ..Document::collection("other")
            },
            vec![Field::typed("string").into()],
        );
        with_name(
            UNIQUE,
            Document::collection("unique"),
            vec![Field::typed("string").into(), Index::unique().into()],
        );
    });
    // Not Comment: MongoDB refuses its index, see
    // `an_index_order_is_sent_as_it_is_written`.
    documents::declare_documents();
    let classes: Vec<&str> = documents::ALL
        .iter()
        .chain(classes)
        .copied()
        .filter(|class| *class != COMMENT)
        .collect();
    TestCase::new(test, &classes)
}

fn collections(t: &TestCase, class: &str) -> BTreeSet<String> {
    t.dm.get_document_database(class)
        .unwrap()
        .list_collection_names(&PhpArray::new())
        .unwrap()
        .into_iter()
        .collect()
}

fn collection_name(t: &TestCase, class: &str) -> String {
    t.dm.get_document_collection(class)
        .unwrap()
        .collection_name()
        .to_owned()
}

fn index_names(t: &TestCase, class: &str) -> BTreeSet<String> {
    t.dm.get_document_collection(class)
        .unwrap()
        .list_indexes(&PhpArray::new())
        .unwrap()
        .iter()
        .map(IndexInfo::name)
        .collect()
}

fn names<const N: usize>(names: [&str; N]) -> BTreeSet<String> {
    names.into_iter().map(str::to_owned).collect()
}

/// `testCreateCollections`, `testCreateDocumentCollection`.
#[test]
fn create_collections_makes_one_collection_per_document() {
    require_server!();
    let t = setup("schema_create_collections", &[CAPPED]);
    t.dm.get_schema_manager()
        .create_collections(None, None)
        .unwrap();

    let created = collections(&t, USER);
    for class in [USER, GROUP, PROJECT, CMS_ARTICLE, CAPPED] {
        assert!(created.contains(&collection_name(&t, class)), "{class}");
    }
    assert!(!created.contains("BaseDocument"), "a mapped superclass");
    assert!(!created.contains("Address"), "an embedded document");
    // The classes of a single collection share the parent's.
    assert_eq!(
        collection_name(&t, PROJECT),
        collection_name(&t, SUB_PROJECT)
    );
    assert!(!created.contains("SubProject"));

    let infos =
        t.dm.get_document_database(CAPPED)
            .unwrap()
            .list_collections(&PhpArray::new())
            .unwrap();
    let capped = infos
        .iter()
        .find(|info| info.name() == "capped")
        .expect("the capped collection");
    assert!(capped.is_capped());
    assert_eq!(Some(1_048_576), capped.capped_size());
    assert_eq!(Some(32), capped.capped_max());
    let users = infos.iter().find(|info| info.name() == "users");
    assert!(!users.expect("the users").is_capped());
}

/// `testEnsureIndexes`, `testEnsureDocumentIndexes`.
#[test]
fn ensure_indexes_creates_the_mapped_indexes() {
    require_server!();
    let t = setup("schema_ensure_indexes", &[UNIQUE]);
    let schema = t.dm.get_schema_manager();
    schema
        .ensure_document_indexes(CMS_ARTICLE, None, None, false)
        .unwrap();
    assert_eq!(names(["_id_", "topic_1"]), index_names(&t, CMS_ARTICLE));
    assert!(
        !collections(&t, CMS_COMMENT).contains(&collection_name(&t, CMS_COMMENT)),
        "another document's indexes"
    );

    schema.ensure_indexes(None, None, false).unwrap();
    assert_eq!(names(["_id_", "topic_1"]), index_names(&t, CMS_COMMENT));
    assert_eq!(
        names(["_id_", "userId_1"]),
        index_names(&t, SIMPLE_REFERENCE_USER)
    );

    let unique =
        t.dm.get_document_collection(UNIQUE)
            .unwrap()
            .list_indexes(&PhpArray::new())
            .unwrap();
    let unique = unique
        .iter()
        .find(|index| index.name() == "name_1")
        .expect("the index");
    assert!(unique.is_unique());
}

/// `#[Index(order: '1')]` of `Documents\Comment`: the string is neither
/// `asc` nor `desc`, so it goes to the server, which refuses it.
#[test]
fn an_index_order_is_sent_as_it_is_written() {
    require_server!();
    let t = documents::test_case("schema_index_order", &[]);
    let (class, message) = thrown(
        t.dm.get_schema_manager()
            .ensure_document_indexes(COMMENT, None, None, false),
    );
    assert_eq!("MongoDB\\Driver\\Exception\\CommandException", class);
    assert!(message.contains("Unknown index plugin '1'"), "{message}");
}

/// `testUpdateDocumentIndexesShouldCreateMappedIndexes`,
/// `testUpdateDocumentIndexesShouldDeleteUnmappedIndexesBeforeCreatingMappedIndexes`.
#[test]
fn update_indexes_drops_unmapped_and_creates_mapped_indexes() {
    require_server!();
    let t = setup("schema_update_indexes", &[UNIQUE]);
    let collection = t.dm.get_document_collection(CMS_ARTICLE).unwrap();
    for field in ["text", "topic"] {
        let mut keys = PhpArray::new();
        keys.insert(field, Value::Int(-1));
        collection
            .create_index(&Value::Array(keys), &PhpArray::new())
            .unwrap();
    }
    // The same keys as the mapped index, without its `unique` option.
    t.dm.get_document_collection(UNIQUE)
        .unwrap()
        .create_index(
            &Value::Array(php_array! { "name" => 1_i64 }),
            &PhpArray::new(),
        )
        .unwrap();

    let schema = t.dm.get_schema_manager();
    for _ in 0..2 {
        schema.update_indexes(None, None).unwrap();
        assert_eq!(names(["_id_", "topic_1"]), index_names(&t, CMS_ARTICLE));
        assert_eq!(names(["_id_", "name_1"]), index_names(&t, UNIQUE));
    }
    let indexes =
        t.dm.get_document_collection(UNIQUE)
            .unwrap()
            .list_indexes(&PhpArray::new())
            .unwrap();
    assert!(
        indexes
            .iter()
            .any(|index| index.name() == "name_1" && index.is_unique())
    );
}

/// `testDeleteIndexes`, `testDeleteDocumentIndexes`.
#[test]
fn delete_indexes_keeps_the_identifier_index() {
    require_server!();
    let t = setup("schema_delete_indexes", &[]);
    let schema = t.dm.get_schema_manager();
    schema.create_collections(None, None).unwrap();
    schema.ensure_indexes(None, None, false).unwrap();

    schema
        .delete_document_indexes(CMS_ARTICLE, None, None)
        .unwrap();
    assert_eq!(names(["_id_"]), index_names(&t, CMS_ARTICLE));
    assert_eq!(names(["_id_", "topic_1"]), index_names(&t, CMS_COMMENT));

    schema.delete_indexes(None, None).unwrap();
    assert_eq!(names(["_id_"]), index_names(&t, CMS_COMMENT));
}

/// `testDropDocumentCollection`, `testDropCollections`.
#[test]
fn drop_collections_removes_the_collections() {
    require_server!();
    let t = setup("schema_drop_collections", &[]);
    let schema = t.dm.get_schema_manager();
    schema.create_collections(None, None).unwrap();

    let mut expected = collections(&t, USER);
    schema.drop_document_collection(GROUP, None, None).unwrap();
    assert!(expected.remove(&collection_name(&t, GROUP)));
    assert_eq!(expected, collections(&t, USER));

    schema.drop_collections(None, None).unwrap();
    assert_eq!(BTreeSet::new(), collections(&t, USER));
}

/// `testDropDocumentDatabase`, `testDropDatabases`.
#[test]
fn drop_databases_removes_every_mapped_database() {
    require_server!();
    let t = setup("schema_drop_databases", &[OTHER_DATABASE]);
    let schema = t.dm.get_schema_manager();
    let configuration = t.dm.get_configuration();
    let default = configuration.get_default_db().unwrap();
    let databases = || -> BTreeSet<String> {
        t.dm.get_client()
            .list_database_names(&PhpArray::new())
            .unwrap()
            .iter()
            .map(|name| name.to_php_string().unwrap().to_string_lossy().into_owned())
            .filter(|name| name == OTHER_DATABASE_NAME || *name == default)
            .collect()
    };
    let both = names([OTHER_DATABASE_NAME, &default]);

    schema.create_collections(None, None).unwrap();
    assert_eq!(both, databases());

    schema
        .drop_document_database(OTHER_DATABASE, None, None)
        .unwrap();
    assert_eq!(names([&default]), databases());

    schema.drop_collections(None, None).unwrap();
    schema.create_collections(None, None).unwrap();
    assert_eq!(both, databases());
    schema.drop_databases(None, None).unwrap();
    assert_eq!(BTreeSet::new(), databases());
}

/// `testCannotCreateIndexesForEmbeddedDocuments` and its like.
#[test]
fn embedded_documents_have_no_collection_to_manage() {
    let t = setup("schema_embedded_documents", &[]);
    let schema = t.dm.get_schema_manager();
    let address = documents::ADDRESS;
    for result in [
        schema.ensure_document_indexes(address, None, None, false),
        schema.update_document_indexes(address, None, None),
        schema.delete_document_indexes(address, None, None),
        schema.create_document_collection(address, None, None),
        schema.drop_document_collection(address, None, None),
        schema.drop_document_database(address, None, None),
    ] {
        assert_eq!("InvalidArgumentException", thrown(result).0);
    }
}

/// What Foundry does before the tests (`dropCollections()`,
/// `createCollections()`, `ensureIndexes()`), and to truncate a class
/// (`getDocumentCollection($class)->deleteMany([])`).
#[test]
fn the_schema_can_be_reset_again_and_again() {
    require_server!();
    let t = setup("schema_reset", &[UNIQUE]);
    let schema = t.dm.get_schema_manager();
    let stored = || {
        t.dm.get_repository(GROUP)
            .unwrap()
            .find_all()
            .unwrap()
            .len()
    };
    let persist = |name: &str| {
        let group = new_group(name);
        t.dm.persist(group.as_object().unwrap()).unwrap();
        t.dm.flush().unwrap();
    };
    for _ in 0..2 {
        schema.drop_collections(None, None).unwrap();
        schema.create_collections(None, None).unwrap();
        schema.ensure_indexes(None, None, false).unwrap();
        t.dm.clear().unwrap();
        assert_eq!(0, stored());
        assert_eq!(names(["_id_", "name_1"]), index_names(&t, UNIQUE));
        persist("before");
        assert_eq!(1, stored());
    }

    t.dm.get_document_collection(GROUP)
        .unwrap()
        .delete_many(&Value::Array(PhpArray::new()), &PhpArray::new())
        .unwrap();
    t.dm.clear().unwrap();
    assert_eq!(0, stored());
    persist("after");
    let groups = t.dm.get_repository(GROUP).unwrap().find_all().unwrap();
    assert_eq!(1, groups.len());
    assert!(collections(&t, GROUP).contains(&collection_name(&t, GROUP)));
    assert!(
        !t.dm
            .get_class_metadata(GROUP)
            .unwrap()
            .read()
            .field_mapping("name")
            .unwrap()
            .contains_key(&Key::from("embedded"))
    );
}

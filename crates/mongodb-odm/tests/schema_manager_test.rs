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
use php2rs_mongodb_mongodb::model::IndexInfo;

use crate::documents::{
    self, CMS_ARTICLE, CMS_COMMENT, COMMENT, GROUP, PROJECT, SIMPLE_REFERENCE_USER, SUB_PROJECT,
    USER, new_group,
};
use crate::support::{TestCase, declare, thrown};
use crate::{require_server, upstream};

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
    upstream::declare();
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
    let both = names([OTHER_DATABASE_NAME, default]);

    schema.create_collections(None, None).unwrap();
    assert_eq!(both, databases());

    schema
        .drop_document_database(OTHER_DATABASE, None, None)
        .unwrap();
    assert_eq!(names([default]), databases());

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

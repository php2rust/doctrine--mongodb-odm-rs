//! Upstream: doctrine/mongodb-odm tests/Tests/DocumentManagerTest.php tests/Tests/ClassMetadataTestUtil.php
//!
//! The `Documents\*` fixtures are declared with the fields these tests
//! use. The `getX()` accessor tests check what the Rust types already
//! guarantee (`assertInstanceOf`), so they call the accessor. `merge` is
//! not ported: the data provider rows for it are left out.

use std::sync::Once;

use php_value::compare::loose_equals;
use php_value::object::StdClass;
use php_value::{Key, PhpArray, Value, php_array};
use php2rust_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, ReferenceOne,
};
use php2rust_doctrine_mongodb_odm::mapping::class_metadata;
use php2rust_doctrine_mongodb_odm::types;
use php2rust_mongodb::ext_mongodb::bson::ObjectId;

use crate::support::{TestCase, declare, get, new_object, set, thrown};

const USER: &str = "Documents\\User";
const FORUM_USER: &str = "Documents\\ForumUser";
const CMS_USER: &str = "Documents\\CmsUser";
const CMS_PHONENUMBER: &str = "Documents\\CmsPhonenumber";
const REFERENCE_STORE_AS_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ReferenceStoreAsDocument";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        declare(
            USER,
            None,
            &["id", "username"],
            ClassAttributes::new(USER)
                .class(Document::collection("users"))
                .property("id", [Id::default().into()])
                .property("username", [Field::typed("string").into()]),
        );
        declare(
            FORUM_USER,
            None,
            &["id", "username"],
            ClassAttributes::new(FORUM_USER)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("username", [Field::typed("string").into()]),
        );
        declare(
            CMS_USER,
            None,
            &["id", "name"],
            ClassAttributes::new(CMS_USER)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("name", [Field::typed("string").into()]),
        );
        let mut phonenumber = Id::strategy("NONE");
        phonenumber.field.r#type = Some("custom_id".to_owned());
        declare(
            CMS_PHONENUMBER,
            None,
            &["phonenumber"],
            ClassAttributes::new(CMS_PHONENUMBER)
                .class(Document::default())
                .property("phonenumber", [phonenumber.into()]),
        );
        let reference = |store_as: &str| {
            let mut reference = ReferenceOne::target(USER);
            store_as.clone_into(&mut reference.0.store_as);
            reference.into()
        };
        declare(
            REFERENCE_STORE_AS_DOCUMENT,
            None,
            &["id", "ref1", "ref2", "ref3", "ref4"],
            ClassAttributes::new(REFERENCE_STORE_AS_DOCUMENT)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("ref1", [reference("id")])
                .property("ref2", [reference("dbRef")])
                .property("ref3", [reference("dbRefWithDb")])
                .property("ref4", [reference("ref")]),
        );
    });
    TestCase::new(
        test,
        &[
            USER,
            FORUM_USER,
            CMS_USER,
            CMS_PHONENUMBER,
            REFERENCE_STORE_AS_DOCUMENT,
        ],
    )
}

/// `ClassMetadataTestUtil::getFieldMapping($mapping)`.
fn get_field_mapping(mapping: PhpArray) -> PhpArray {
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

#[test]
fn testGetConnection() {
    let t = setup("DocumentManagerTest::testGetConnection");
    let _client = t.dm.get_client();
}

#[test]
fn testGetMetadataFactory() {
    let t = setup("DocumentManagerTest::testGetMetadataFactory");
    let _factory = t.dm.get_metadata_factory();
}

#[test]
fn testGetConfiguration() {
    let t = setup("DocumentManagerTest::testGetConfiguration");
    let _configuration = t.dm.get_configuration();
}

#[test]
fn testGetUnitOfWork() {
    let t = setup("DocumentManagerTest::testGetUnitOfWork");
    let _uow = t.dm.get_unit_of_work();
}

#[test]
fn testGetEventManager() {
    let t = setup("DocumentManagerTest::testGetEventManager");
    let _event_manager = t.dm.get_event_manager();
}

#[test]
fn testGetSchemaManager() {
    let t = setup("DocumentManagerTest::testGetSchemaManager");
    let _schema_manager = t.dm.get_schema_manager();
}

#[test]
fn testGetPartialReference() {
    let t = setup("DocumentManagerTest::testGetPartialReference");
    let id = ObjectId::generate().object();
    let user = t.dm.get_partial_reference(CMS_USER, &id).unwrap();
    assert!(t.dm.contains(&user));
    assert!(loose_equals(&id, &get(&user, "id")));
    assert!(get(&user, "name").is_null());
}

#[test]
fn testDocumentManagerIsClosedAccessor() {
    let t = setup("DocumentManagerTest::testDocumentManagerIsClosedAccessor");
    assert!(t.dm.is_open());
    t.dm.close().unwrap();
    assert!(!t.dm.is_open());
}

#[test]
fn testAffectedByErrorIfClosedException() {
    for method in ["flush", "persist", "remove", "refresh"] {
        let t = setup("DocumentManagerTest::testAffectedByErrorIfClosedException");
        t.dm.close().unwrap();
        let Value::Object(object) = StdClass::object(PhpArray::new()) else {
            unreachable!();
        };
        let result = match method {
            "flush" => t.dm.flush(),
            "persist" => t.dm.persist(&object),
            "remove" => t.dm.remove(&object),
            _ => t.dm.refresh(&object),
        };
        let (class, message) = thrown(result);
        assert_eq!(
            "Doctrine\\ODM\\MongoDB\\MongoDBException", class,
            "{method}"
        );
        assert!(message.contains("closed"), "{method}: {message}");
    }
}

#[test]
fn testCannotCreateDbRefWithoutId() {
    let t = setup("DocumentManagerTest::testCannotCreateDbRefWithoutId");
    let d = new_object(USER);
    let (class, message) = thrown(t.dm.create_reference(
        &d,
        &php_array! { "storeAs" => class_metadata::REFERENCE_STORE_AS_DB_REF },
    ));
    assert_eq!("RuntimeException", class);
    assert_eq!(
        "Cannot create a DBRef for class Documents\\User without an identifier. Have you forgotten to persist/merge the document first?",
        message
    );
}

#[test]
fn testCreateDbRefWithNonNullEmptyId() {
    let t = setup("DocumentManagerTest::testCreateDbRefWithNonNullEmptyId");
    let phonenumber = new_object(CMS_PHONENUMBER);
    set(&phonenumber, "phonenumber", 0_i64);
    t.dm.persist(&phonenumber).unwrap();

    let db_ref =
        t.dm.create_reference(
            &phonenumber,
            &get_field_mapping(php_array! {
                "storeAs" => class_metadata::REFERENCE_STORE_AS_DB_REF,
                "targetDocument" => CMS_PHONENUMBER,
            }),
        )
        .unwrap();

    assert!(
        Value::Array(php_array! { "$ref" => "CmsPhonenumber", "$id" => 0_i64 }).identical(&db_ref),
        "{db_ref:?}"
    );
}

#[test]
fn testDifferentStoreAsDbReferences() {
    let t = setup("DocumentManagerTest::testDifferentStoreAsDbReferences");
    let r = new_object(USER);
    t.dm.persist(&r).unwrap();
    let class =
        t.dm.get_class_metadata(REFERENCE_STORE_AS_DOCUMENT)
            .unwrap();
    let mapping = |field: &str| class.read().association_mapping(field).cloned().unwrap();

    let db_ref = t.dm.create_reference(&r, &mapping("ref1")).unwrap();
    assert!(
        db_ref
            .as_object()
            .is_some_and(|o| o.downcast_ref::<ObjectId>().is_some())
    );

    let keys = |value: &Value| -> Vec<String> {
        let Value::Array(array) = value else {
            panic!("{value:?} is not an array");
        };
        array
            .keys()
            .map(|k| match k {
                Key::Int(i) => i.to_string(),
                Key::Str(s) => s.to_string_lossy().into_owned(),
            })
            .collect()
    };

    let db_ref = t.dm.create_reference(&r, &mapping("ref2")).unwrap();
    assert_eq!(vec!["$ref", "$id"], keys(&db_ref));

    let db_ref = t.dm.create_reference(&r, &mapping("ref3")).unwrap();
    assert_eq!(vec!["$ref", "$id", "$db"], keys(&db_ref));

    let db_ref = t.dm.create_reference(&r, &mapping("ref4")).unwrap();
    assert_eq!(vec!["id"], keys(&db_ref));
}

#[test]
fn testGetClassNameForAssociation() {
    let t = setup("DocumentManagerTest::testGetClassNameForAssociation");
    let mapping = get_field_mapping(php_array! {
        "discriminatorField" => "type",
        "discriminatorMap" => php_array! { "forum_user" => FORUM_USER },
        "targetDocument" => USER,
    });
    let data = Value::Array(php_array! { "type" => "forum_user" });

    assert_eq!(
        FORUM_USER,
        t.dm.get_class_name_for_association(&mapping, &data)
            .unwrap()
    );
}

#[test]
fn testGetClassNameForAssociationReturnsTargetDocumentWithNullData() {
    let t = setup(
        "DocumentManagerTest::testGetClassNameForAssociationReturnsTargetDocumentWithNullData",
    );
    let mapping = get_field_mapping(php_array! { "targetDocument" => USER });
    assert_eq!(
        USER,
        t.dm.get_class_name_for_association(&mapping, &Value::Null)
            .unwrap()
    );
}

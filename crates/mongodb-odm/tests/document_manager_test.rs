//! Upstream: doctrine/mongodb-odm tests/Tests/DocumentManagerTest.php

use std::ptr;
use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use php2rs_doctrine_event_manager::{
    EventArgs, EventListener, EventManager, EventManagerInterface, ListenerError,
};
use php2rs_doctrine_mongodb_odm::document_manager::document_manager_of;
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Id, ReferenceOne,
};
use php2rs_doctrine_mongodb_odm::mapping::class_metadata;
use php2rs_doctrine_mongodb_odm::mapping::class_metadata_factory::ClassMetadataFactory;
use php2rs_doctrine_mongodb_odm::schema_manager::SchemaManager;
use php2rs_doctrine_mongodb_odm::{
    Configuration, DocumentManager, ProxyFactory, UnitOfWork, event,
};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::ObjectId;

use crate::class_metadata_test_util::get_field_mapping;
use crate::documents::{self, CMS_PHONENUMBER, CMS_USER, FORUM_USER, USER};
use crate::support::{TestCase, assert_instance_of, declare, get, new_object, set, thrown};

const REFERENCE_STORE_AS_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ReferenceStoreAsDocument";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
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
    documents::test_case(test, &[REFERENCE_STORE_AS_DOCUMENT])
}

#[test]
fn testGetConnection() {
    let t = setup("DocumentManagerTest::testGetConnection");
    assert_instance_of::<Client>(t.dm.get_client());
    assert!(ptr::eq(t.dm.get_client(), t.dm.get_client()));
}

/// `$manager instanceof DocumentManager` for a persistence manager.
#[test]
fn document_manager_of_an_object_manager() {
    let t = setup("DocumentManagerTest::document_manager_of_an_object_manager");
    let dm = document_manager_of(t.dm.clone()).expect("a document manager");
    assert!(Arc::ptr_eq(&dm, &t.dm));
}

#[test]
fn testGetMetadataFactory() {
    let t = setup("DocumentManagerTest::testGetMetadataFactory");
    assert_instance_of::<ClassMetadataFactory>(&**t.dm.get_metadata_factory());
    assert!(Arc::ptr_eq(
        t.dm.get_metadata_factory(),
        t.dm.get_metadata_factory()
    ));
}

#[test]
fn testGetConfiguration() {
    let t = setup("DocumentManagerTest::testGetConfiguration");
    assert_instance_of::<Configuration>(&*t.dm.get_configuration());
    assert!(Arc::ptr_eq(
        &t.dm.get_configuration(),
        &t.dm.get_configuration()
    ));
}

#[test]
fn testGetUnitOfWork() {
    let t = setup("DocumentManagerTest::testGetUnitOfWork");
    assert_instance_of::<UnitOfWork>(t.dm.get_unit_of_work());
    assert!(ptr::eq(t.dm.get_unit_of_work(), t.dm.get_unit_of_work()));
}

#[test]
fn testGetEventManager() {
    let t = setup("DocumentManagerTest::testGetEventManager");
    let events: Arc<dyn EventManagerInterface> = t.dm.get_event_manager();
    assert!(Arc::ptr_eq(&events, &t.dm.get_event_manager()));
}

/// A listener that does nothing.
struct NoOpListener;

impl EventListener for NoOpListener {
    fn call(&self, _event_name: &str, _event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        Ok(())
    }
}

/// Document managers created with one event manager share its listeners.
#[test]
fn a_given_event_manager_is_shared() {
    let t = setup("DocumentManagerTest::shared_event_manager");
    let events: Arc<dyn EventManagerInterface> = Arc::new(EventManager::new());
    let [first, second] = [(); 2].map(|()| {
        let client = t.dm.get_client().clone();
        DocumentManager::create(Some(client), None, Some(Arc::clone(&events)))
            .expect("a document manager")
    });
    first
        .get_event_manager()
        .add_event_listener(&[event::POST_LOAD], Arc::new(NoOpListener));
    assert!(second.get_event_manager().has_listeners(event::POST_LOAD));
    assert!(events.has_listeners(event::POST_LOAD));
}

#[test]
fn testGetSchemaManager() {
    let t = setup("DocumentManagerTest::testGetSchemaManager");
    assert_instance_of::<SchemaManager>(t.dm.get_schema_manager());
    assert!(ptr::eq(
        t.dm.get_schema_manager(),
        t.dm.get_schema_manager()
    ));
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

/// `testAffectedByErrorIfClosedException` without `merge`, which is not
/// ported.
#[test]
fn methods_of_a_closed_document_manager_throw() {
    for method in ["flush", "persist", "remove", "refresh"] {
        let t = setup("closed_document_manager");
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
fn testGetProxyFactory() {
    let t = setup("DocumentManagerTest::testGetProxyFactory");
    assert_instance_of::<ProxyFactory>(t.dm.get_proxy_factory());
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

//! Upstream: doctrine/mongodb-odm tests/Tests/UnitOfWorkTest.php tests/Tests/Mocks/PreUpdateListenerMock.php tests/Tests/Mocks/ExceptionThrowingListenerMock.php

use std::any::Any;
use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_event_manager::{EventArgs, EventListener, EventSubscriber, ListenerError};
use php2rs_doctrine_mongodb_odm::event::{self, ManagerEventArgs};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, EmbedOne, EmbeddedDocument, Field, Id, MappedSuperclass,
    MappingAttribute, register_attributes,
};
use php2rs_doctrine_mongodb_odm::object::{register_method, void_method};
use php2rs_doctrine_mongodb_odm::unit_of_work::{STATE_MANAGED, STATE_NEW, STATE_REMOVED};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::ObjectId;

use crate::array_collection::array_collection;
use crate::class_metadata_test_util::get_field_mapping;
use crate::documents::{
    self, ADDRESS, FORUM_AVATAR, FORUM_STAR, FORUM_USER, USER, new_group, new_phonenumber, new_user,
};
use crate::require_server;
use crate::support::{
    TestCase, append, assert_same, at, declare, declare_class_info, get, index, is_lazy_object,
    new_object, new_object_id, object, set, thrown,
};

const PARENT_ASSOCIATION_TEST: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ParentAssociationTest";
const ARRAY_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ArrayDocument";
const UOW_CUSTOM_ID_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\UowCustomIdDocument";
const EMBEDDED_UPSERT_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\EmbeddedUpsertDocument";
const EMBEDDED_DOCUMENT_WITHOUT_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\EmbeddedDocumentWithoutId";
const EMBEDDED_DOCUMENT_WITH_ID: &str = "Doctrine\\ODM\\MongoDB\\Tests\\EmbeddedDocumentWithId";
const EMBEDDED_DOCUMENT_WITH_ID_STRATEGY_NONE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\EmbeddedDocumentWithIdStrategyNone";
const PERSIST_REMOVED_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\PersistRemovedEmbeddedDocument";
const MAPPED_SUPERCLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\MappedSuperclass";
const NOT_SAVED: &str = "Documents\\Functional\\NotSaved";

const CLASSES: [&str; 9] = [
    ARRAY_DOCUMENT,
    UOW_CUSTOM_ID_DOCUMENT,
    EMBEDDED_UPSERT_DOCUMENT,
    EMBEDDED_DOCUMENT_WITHOUT_ID,
    EMBEDDED_DOCUMENT_WITH_ID,
    EMBEDDED_DOCUMENT_WITH_ID_STRATEGY_NONE,
    PERSIST_REMOVED_EMBEDDED_DOCUMENT,
    MAPPED_SUPERCLASS,
    NOT_SAVED,
];

/// A class that has only an `$id`.
fn declare_with_id(class: &str, id: Id, document: impl Into<MappingAttribute>) {
    declare(
        class,
        None,
        &["id"],
        ClassAttributes::new(class)
            .class(document)
            .property("id", [id.into()]),
    );
}

fn declare_documents() {
    declare_class_info(
        ClassInfo::class(PARENT_ASSOCIATION_TEST).property(PropertyInfo::new("name")),
    );
    declare(
        ARRAY_DOCUMENT,
        None,
        &["id", "data"],
        ClassAttributes::new(ARRAY_DOCUMENT)
            .class(Document::default())
            .property("id", [Id::default().into()])
            .property("data", [Field::typed("hash").into()]),
    );
    let mut custom_id = Id::default();
    custom_id.field.r#type = Some("custom_id".to_owned());
    declare_with_id(UOW_CUSTOM_ID_DOCUMENT, custom_id, Document::default());
    declare_with_id(EMBEDDED_UPSERT_DOCUMENT, Id::default(), EmbeddedDocument);
    declare_with_id(
        EMBEDDED_DOCUMENT_WITH_ID_STRATEGY_NONE,
        Id::strategy("none"),
        EmbeddedDocument,
    );
    declare_with_id(
        MAPPED_SUPERCLASS,
        Id::default(),
        MappedSuperclass::default(),
    );
    declare(
        EMBEDDED_DOCUMENT_WITHOUT_ID,
        None,
        &[],
        ClassAttributes::new(EMBEDDED_DOCUMENT_WITHOUT_ID).class(EmbeddedDocument),
    );
    declare_embedded_document_with_id();
    declare(
        PERSIST_REMOVED_EMBEDDED_DOCUMENT,
        None,
        &["id", "embedded"],
        ClassAttributes::new(PERSIST_REMOVED_EMBEDDED_DOCUMENT)
            .class(Document::default())
            .property("id", [Id::default().into()])
            .property(
                "embedded",
                [EmbedOne::target(EMBEDDED_DOCUMENT_WITH_ID).into()],
            ),
    );
    let mut not_saved = Field::default();
    not_saved.field.not_saved = true;
    declare(
        NOT_SAVED,
        None,
        &["id", "name", "notSaved"],
        ClassAttributes::new(NOT_SAVED)
            .class(Document::collection("functional_tests"))
            .property("id", [Id::default().into()])
            .property("name", [Field::default().into()])
            .property("notSaved", [not_saved.into()]),
    );
}

fn declare_embedded_document_with_id() {
    declare_class_info(
        ClassInfo::class(EMBEDDED_DOCUMENT_WITH_ID)
            .property(PropertyInfo::new("preRemove").default_value(Value::Bool(false)))
            .property(PropertyInfo::new("id")),
    );
    register_attributes(
        ClassAttributes::new(EMBEDDED_DOCUMENT_WITH_ID)
            .class(EmbeddedDocument)
            .property("id", [Id::default().into()])
            .method(
                "preRemove",
                [MappingAttribute::LifecycleCallback(event::PRE_REMOVE)],
            ),
    );
    register_method(
        EMBEDDED_DOCUMENT_WITH_ID,
        "preRemove",
        void_method(|this, _| {
            set(this, "preRemove", true);
            Ok(())
        }),
    );
}

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(declare_documents);
    documents::test_case(test, &CLASSES)
}

fn commit(t: &TestCase) {
    t.dm.get_unit_of_work().commit(&PhpArray::new()).unwrap();
}

/// `spl_object_id($object)`.
fn spl_object_id(object: &Object) -> Value {
    let id = Arc::as_ptr(object).cast::<()>().addr();
    Value::Int(i64::try_from(id).expect("an object id"))
}

/// `$uow->getDocumentChangeSet($document)[$field]`.
fn change(t: &TestCase, document: &Object, field: &str) -> Value {
    let change_set = t.dm.get_unit_of_work().get_document_change_set(document);
    at(&Value::Array(change_set), field)
}

struct PreUpdateListenerMock;

impl EventListener for PreUpdateListenerMock {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        if event_name == event::ON_FLUSH {
            let args = (event_args as &dyn Any)
                .downcast_ref::<ManagerEventArgs>()
                .expect("OnFlushEventArgs");
            let dm = args.get_document_manager();
            let uow = dm.get_unit_of_work();
            for document in uow.get_scheduled_document_updates() {
                uow.clear_document_change_set(&document);
            }
        }
        Ok(())
    }
}

impl EventSubscriber for PreUpdateListenerMock {
    fn get_subscribed_events(&self) -> Vec<String> {
        vec![event::ON_FLUSH.to_owned(), event::PRE_UPDATE.to_owned()]
    }
}

struct ExceptionThrowingListenerMock;

impl EventListener for ExceptionThrowingListenerMock {
    fn call(&self, _event_name: &str, _event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        Err(Box::new(Thrown::new(
            "Exception",
            "This should not happen",
            0,
        )))
    }
}

impl EventSubscriber for ExceptionThrowingListenerMock {
    fn get_subscribed_events(&self) -> Vec<String> {
        vec![event::ON_FLUSH.to_owned()]
    }
}

#[test]
fn testPartialClear() {
    let t = setup("UnitOfWorkTest::testPartialClear");
    let uow = t.dm.get_unit_of_work();
    let user = new_object(FORUM_USER);
    let avatar = new_object(FORUM_AVATAR);
    uow.persist(&avatar).unwrap();
    uow.persist(&user).unwrap();

    uow.clear(Some(FORUM_USER)).unwrap();

    assert!(!uow.is_scheduled_for_insert(&user));
    assert!(uow.is_scheduled_for_insert(&avatar));
}

#[test]
fn testIsDocumentScheduled() {
    let t = setup("UnitOfWorkTest::testIsDocumentScheduled");
    let uow = t.dm.get_unit_of_work();
    let class = t.dm.get_class_metadata(FORUM_USER).unwrap();
    let user = new_object(FORUM_USER);
    assert!(!uow.is_document_scheduled(&user));
    uow.schedule_for_insert(&class, &user).unwrap();
    assert!(uow.is_document_scheduled(&user));
}

#[test]
fn testScheduleForInsert() {
    let t = setup("UnitOfWorkTest::testScheduleForInsert");
    let uow = t.dm.get_unit_of_work();
    let class = t.dm.get_class_metadata(FORUM_USER).unwrap();
    let user = new_object(FORUM_USER);
    assert!(!uow.is_scheduled_for_insert(&user));
    uow.schedule_for_insert(&class, &user).unwrap();
    assert!(uow.is_scheduled_for_insert(&user));
}

#[test]
fn testScheduleForUpsert() {
    let t = setup("UnitOfWorkTest::testScheduleForUpsert");
    let uow = t.dm.get_unit_of_work();
    let class = t.dm.get_class_metadata(FORUM_USER).unwrap();
    let user = new_object(FORUM_USER);
    set(&user, "id", ObjectId::generate().object());
    assert!(!uow.is_scheduled_for_insert(&user));
    assert!(!uow.is_scheduled_for_upsert(&user));
    uow.schedule_for_upsert(&class, &user).unwrap();
    assert!(!uow.is_scheduled_for_insert(&user));
    assert!(uow.is_scheduled_for_upsert(&user));
}

#[test]
fn testGetScheduledDocumentUpserts() {
    let t = setup("UnitOfWorkTest::testGetScheduledDocumentUpserts");
    let uow = t.dm.get_unit_of_work();
    let class = t.dm.get_class_metadata(FORUM_USER).unwrap();
    let user = new_object(FORUM_USER);
    set(&user, "id", ObjectId::generate().object());
    assert_eq!(0, uow.get_scheduled_document_upserts().len());
    uow.schedule_for_upsert(&class, &user).unwrap();
    let upserts = uow.get_scheduled_document_upserts();
    assert_eq!(1, upserts.len());
    assert_same(&user, &upserts[0]);
}

#[test]
fn testScheduleForEmbeddedUpsert() {
    let t = setup("UnitOfWorkTest::testScheduleForEmbeddedUpsert");
    let uow = t.dm.get_unit_of_work();
    let test = new_object(EMBEDDED_UPSERT_DOCUMENT);
    set(&test, "id", new_object_id());
    assert!(!uow.is_scheduled_for_insert(&test));
    assert!(!uow.is_scheduled_for_upsert(&test));
    uow.persist(&test).unwrap();
    assert!(uow.is_scheduled_for_insert(&test));
    assert!(!uow.is_scheduled_for_upsert(&test));
}

#[test]
fn testScheduleForUpsertWithNonObjectIdValues() {
    let t = setup("UnitOfWorkTest::testScheduleForUpsertWithNonObjectIdValues");
    let uow = t.dm.get_unit_of_work();
    let doc = new_object(UOW_CUSTOM_ID_DOCUMENT);
    set(&doc, "id", "string");
    let class = t.dm.get_class_metadata(doc.class()).unwrap();
    assert!(!uow.is_scheduled_for_insert(&doc));
    assert!(!uow.is_scheduled_for_upsert(&doc));
    uow.schedule_for_upsert(&class, &doc).unwrap();
    assert!(!uow.is_scheduled_for_insert(&doc));
    assert!(uow.is_scheduled_for_upsert(&doc));
}

#[test]
fn testScheduleForInsertShouldNotUpsertDocumentsWithInconsistentIdValues() {
    let t = setup("UnitOfWorkTest::testScheduleForInsertShouldNotUpsertDocuments");
    let uow = t.dm.get_unit_of_work();
    let class = t.dm.get_class_metadata(FORUM_USER).unwrap();
    let user = new_object(FORUM_USER);
    set(&user, "id", 1_i64);
    assert!(!uow.is_scheduled_for_insert(&user));
    assert!(!uow.is_scheduled_for_upsert(&user));
    uow.schedule_for_insert(&class, &user).unwrap();
    assert!(uow.is_scheduled_for_insert(&user));
    assert!(!uow.is_scheduled_for_upsert(&user));
}

#[test]
fn testRegisterRemovedOnNewEntityIsIgnored() {
    let t = setup("UnitOfWorkTest::testRegisterRemovedOnNewEntityIsIgnored");
    let uow = t.dm.get_unit_of_work();
    let user = new_object(FORUM_USER);
    set(&user, "username", "romanb");
    assert!(!uow.is_scheduled_for_delete(&user));
    uow.schedule_for_delete(&user, false).unwrap();
    assert!(!uow.is_scheduled_for_delete(&user));
}

#[test]
fn testScheduleForDeleteShouldUnregisterScheduledUpserts() {
    let t = setup("UnitOfWorkTest::testScheduleForDeleteShouldUnregisterScheduledUpserts");
    let uow = t.dm.get_unit_of_work();
    let class = t.dm.get_class_metadata(FORUM_USER).unwrap();
    let user = new_object(FORUM_USER);
    set(&user, "id", ObjectId::generate().object());
    let scheduled = || {
        (
            uow.is_scheduled_for_insert(&user),
            uow.is_scheduled_for_upsert(&user),
            uow.is_scheduled_for_delete(&user),
        )
    };
    assert_eq!((false, false, false), scheduled());
    uow.schedule_for_upsert(&class, &user).unwrap();
    assert_eq!((false, true, false), scheduled());
    uow.schedule_for_delete(&user, false).unwrap();
    assert_eq!((false, false, true), scheduled());
}

#[test]
fn testThrowsOnPersistOfMappedSuperclass() {
    let t = setup("UnitOfWorkTest::testThrowsOnPersistOfMappedSuperclass");
    let (class, _) = thrown(
        t.dm.get_unit_of_work()
            .persist(&new_object(MAPPED_SUPERCLASS)),
    );
    assert_eq!("Doctrine\\ODM\\MongoDB\\MongoDBException", class);
}

#[test]
fn testParentAssociations() {
    let t = setup("UnitOfWorkTest::testParentAssociations");
    let uow = t.dm.get_unit_of_work();
    let [a, b, parent, document] = ["a", "b", "c", "c"].map(|name| {
        let object = new_object(PARENT_ASSOCIATION_TEST);
        set(&object, "name", name);
        object
    });
    let mapping = |name: &str| get_field_mapping(php_array! { "name" => name });

    uow.set_parent_association(&b, mapping("b"), Some(a), "b");
    uow.set_parent_association(&parent, mapping("c"), Some(b), "b.c");
    uow.set_parent_association(&document, mapping("c"), Some(parent.clone()), "b.c.d");

    let (found_mapping, found_parent, path) = uow
        .get_parent_association(&document)
        .expect("an association");
    assert!(loose_equals(
        &Value::Array(mapping("c")),
        &Value::Array(found_mapping)
    ));
    assert_same(&parent, &found_parent.expect("a parent"));
    assert_eq!("b.c.d", path);
}

#[test]
fn testPreUpdateTriggeredWithEmptyChangeset() {
    require_server!();
    let t = setup("UnitOfWorkTest::testPreUpdateTriggeredWithEmptyChangeset");
    let events = t.dm.get_event_manager();
    events.add_event_subscriber(Arc::new(PreUpdateListenerMock));
    let user = new_object(FORUM_USER);
    set(&user, "username", "12345");

    t.dm.persist(&user).unwrap();
    t.dm.flush().unwrap();

    set(&user, "username", "1234");
    t.dm.persist(&user).unwrap();
    t.dm.flush().unwrap();
}

/// The change set of a found user's `property`, a reference to a `class`,
/// after it is computed again.
fn recompute_reference(test: &str, property: &str, class: &str) -> PhpArray {
    let t = setup(test);
    let user = new_object(FORUM_USER);
    set(&user, "username", "12345");
    set(&user, property, Value::Object(new_object(class)));
    t.dm.persist(&user).unwrap();
    t.dm.flush().unwrap();
    let id = get(&user, "id");
    t.dm.clear().unwrap();

    let user = t.dm.find(FORUM_USER, &id).unwrap().expect("the user");
    let referenced = get(&user, property);
    let referenced = object(&referenced);
    assert!(is_lazy_object(referenced));

    let class_metadata = t.dm.get_class_metadata(class).unwrap();
    let uow = t.dm.get_unit_of_work();
    uow.recompute_single_document_change_set(&class_metadata, referenced)
        .unwrap();
    uow.get_document_change_set(referenced)
}

#[test]
fn testRecomputeChangesetForUninitializedProxyDoesNotCreateChangeset() {
    require_server!();
    let change_set = recompute_reference(
        "UnitOfWorkTest::testRecomputeChangesetForUninitializedProxyDoesNotCreateChangeset",
        "avatar",
        FORUM_AVATAR,
    );
    assert_eq!(PhpArray::new(), change_set);
}

#[test]
fn testRecomputeChangesetForNativeLazyGhostWithOnlyIdDoesNotCreateChangeset() {
    require_server!();
    let change_set = recompute_reference(
        "UnitOfWorkTest::testRecomputeChangesetForNativeLazyGhostWithOnlyId",
        "star",
        FORUM_STAR,
    );
    assert_eq!(PhpArray::new(), change_set);
}

#[test]
fn testNotSaved() {
    let t = setup("UnitOfWorkTest::testNotSaved");
    let test = new_object(NOT_SAVED);
    set(&test, "name", "test");
    set(&test, "notSaved", "Jon");
    t.dm.persist(&test).unwrap();

    let uow = t.dm.get_unit_of_work();
    uow.compute_change_sets().unwrap();
    let change_set = uow.get_document_change_set(&test);
    assert!(!change_set.contains_key(&Key::from("notSaved")));
}

#[test]
fn testScheduleForUpdateWithArrays() {
    require_server!();
    let array = |key: &str, value: Value| {
        let mut array = PhpArray::new();
        array.insert(key, value);
        Value::Array(array)
    };
    let foo_bar = || array("foo", Value::from("bar"));
    let cases = [
        (Value::Null, array("bar", Value::from("foo")), true),
        (foo_bar(), Value::Null, true),
        (foo_bar(), array("bar", Value::from("foo")), true),
        (foo_bar(), array("foo", Value::from("foo")), true),
        (foo_bar(), foo_bar(), false),
        (foo_bar(), array("foo", Value::Bool(true)), true),
        (foo_bar(), array("foo", Value::Int(99)), true),
        (
            array("foo", Value::Int(99)),
            array("foo", Value::Bool(true)),
            true,
        ),
        (
            array("foo", Value::Bool(true)),
            array("foo", Value::Bool(true)),
            false,
        ),
    ];
    for (i, (orig_data, update_data, should_in_update)) in cases.into_iter().enumerate() {
        let t = setup(&format!(
            "UnitOfWorkTest::testScheduleForUpdateWithArrays{i}"
        ));
        let uow = t.dm.get_unit_of_work();
        let array_test = new_object(ARRAY_DOCUMENT);
        set(&array_test, "data", orig_data);
        uow.persist(&array_test).unwrap();
        uow.compute_change_sets().unwrap();
        commit(&t);

        set(&array_test, "data", update_data);
        uow.compute_change_sets().unwrap();
        assert_eq!(
            should_in_update,
            uow.is_scheduled_for_update(&array_test),
            "case {i}"
        );
        commit(&t);
        assert!(!uow.is_scheduled_for_update(&array_test), "case {i}");
    }
}

fn assert_registered_embedded_identifier(test: &str, class: &str) {
    let t = setup(test);
    let uow = t.dm.get_unit_of_work();
    let document = new_object(class);
    let oid = spl_object_id(&document);
    uow.register_managed(&document, &Value::Null, PhpArray::new())
        .unwrap();
    assert_eq!(oid, uow.get_document_identifier(&document));
}

#[test]
fn testRegisterManagedEmbeddedDocumentWithMappedIdAndNullValue() {
    assert_registered_embedded_identifier("UnitOfWorkTest::mapped_id", EMBEDDED_DOCUMENT_WITH_ID);
}

#[test]
fn testRegisterManagedEmbeddedDocumentWithoutMappedId() {
    assert_registered_embedded_identifier("UnitOfWorkTest::no_id", EMBEDDED_DOCUMENT_WITHOUT_ID);
}

#[test]
fn testRegisterManagedEmbeddedDocumentWithMappedIdStrategyNoneAndNullValue() {
    assert_registered_embedded_identifier(
        "UnitOfWorkTest::id_strategy_none",
        EMBEDDED_DOCUMENT_WITH_ID_STRATEGY_NONE,
    );
}

#[test]
fn testPersistRemovedDocument() {
    require_server!();
    let t = setup("UnitOfWorkTest::testPersistRemovedDocument");
    let uow = t.dm.get_unit_of_work();
    let user = new_object(FORUM_USER);
    set(&user, "username", "jwage");

    uow.persist(&user).unwrap();
    commit(&t);
    assert_eq!(STATE_MANAGED, uow.get_document_state(&user, None).unwrap());

    uow.remove(&user).unwrap();
    assert_eq!(STATE_REMOVED, uow.get_document_state(&user, None).unwrap());

    uow.persist(&user).unwrap();
    assert_eq!(STATE_MANAGED, uow.get_document_state(&user, None).unwrap());
    commit(&t);

    let repository = t.dm.get_repository(FORUM_USER).unwrap();
    assert!(repository.find(&get(&user, "id")).unwrap().is_some());
}

#[test]
fn testRemovePersistedButNotFlushedDocument() {
    require_server!();
    let t = setup("UnitOfWorkTest::testRemovePersistedButNotFlushedDocument");
    let uow = t.dm.get_unit_of_work();
    let user = new_object(FORUM_USER);
    set(&user, "username", "jwage");

    uow.persist(&user).unwrap();
    uow.remove(&user).unwrap();
    commit(&t);

    let repository = t.dm.get_repository(FORUM_USER).unwrap();
    assert!(repository.find(&get(&user, "id")).unwrap().is_none());
}

#[test]
fn testPersistRemovedEmbeddedDocument() {
    require_server!();
    let t = setup("UnitOfWorkTest::testPersistRemovedEmbeddedDocument");
    let uow = t.dm.get_unit_of_work();
    let test = new_object(PERSIST_REMOVED_EMBEDDED_DOCUMENT);
    set(
        &test,
        "embedded",
        Value::Object(new_object(EMBEDDED_DOCUMENT_WITH_ID)),
    );
    uow.persist(&test).unwrap();
    commit(&t);
    uow.clear(None).unwrap();

    let test =
        t.dm.get_repository(PERSIST_REMOVED_EMBEDDED_DOCUMENT)
            .unwrap()
            .find(&get(&test, "id"))
            .unwrap()
            .expect("the document");
    let Value::Object(embedded) = get(&test, "embedded") else {
        panic!("an embedded document");
    };

    uow.remove(&test).unwrap();

    assert_eq!(STATE_REMOVED, uow.get_document_state(&test, None).unwrap());
    assert!(uow.is_scheduled_for_delete(&test));

    // removing a top level document should cascade to embedded documents
    assert_eq!(
        STATE_REMOVED,
        uow.get_document_state(&embedded, None).unwrap()
    );
    assert!(uow.is_scheduled_for_delete(&embedded));

    uow.persist(&test).unwrap();
    commit(&t);

    assert_eq!(Value::Bool(false), get(&embedded, "preRemove"));
    assert_eq!(STATE_MANAGED, uow.get_document_state(&test, None).unwrap());
    assert_eq!(
        STATE_MANAGED,
        uow.get_document_state(&embedded, None).unwrap()
    );
}

#[test]
fn testPersistingEmbeddedDocumentWithoutIdentifier() {
    require_server!();
    let t = setup("UnitOfWorkTest::testPersistingEmbeddedDocumentWithoutIdentifier");
    let uow = t.dm.get_unit_of_work();
    let address = new_object(ADDRESS);
    let user = new_user();
    set(&user, "address", Value::Object(address.clone()));

    assert_eq!(STATE_NEW, uow.get_document_state(&address, None).unwrap());
    assert!(!uow.is_in_identity_map(&address).unwrap());
    assert!(uow.get_document_identifier(&address).is_null());

    uow.persist(&user).unwrap();

    assert_eq!(
        STATE_MANAGED,
        uow.get_document_state(&address, None).unwrap()
    );
    assert!(uow.is_in_identity_map(&address).unwrap());
    assert!(uow.is_scheduled_for_insert(&address));
    assert_eq!(
        spl_object_id(&address),
        uow.get_document_identifier(&address)
    );

    commit(&t);

    assert!(uow.is_in_identity_map(&address).unwrap());
    assert!(!uow.is_scheduled_for_insert(&address));
}

#[test]
fn testEmbeddedDocumentChangeSets() {
    require_server!();
    let t = setup("UnitOfWorkTest::testEmbeddedDocumentChangeSets");
    let uow = t.dm.get_unit_of_work();
    let address = new_object(ADDRESS);
    let user = new_user();
    set(&user, "address", Value::Object(address.clone()));

    uow.persist(&user).unwrap();

    uow.compute_change_sets().unwrap();
    assert!(!uow.get_document_change_set(&address).is_empty());

    commit(&t);

    set(&address, "city", "Nashville");

    uow.compute_change_sets().unwrap();
    assert_eq!(
        Value::from("Nashville"),
        index(&change(&t, &address, "city"), 1)
    );
}

#[test]
fn testDirtyReferenceManyCollectionIsDetectedAsChanged() {
    require_server!();
    let t = setup("UnitOfWorkTest::testDirtyReferenceManyCollectionIsDetectedAsChanged");
    let uow = t.dm.get_unit_of_work();
    let group = new_group("Admins");
    let user = new_user();

    uow.persist(group.as_object().unwrap()).unwrap();
    uow.persist(&user).unwrap();
    commit(&t);

    // Add a reference to the same PersistentCollection instance.
    append(&user, "groups", group);
    uow.compute_change_sets().unwrap();

    let change_set = uow.get_document_change_set(&user);
    assert!(change_set.contains_key(&Key::from("groups")));
}

/// `[$old, $new]`.
fn pair(old: &str, new: &str) -> Value {
    Value::Array(PhpArray::list([old.into(), new.into()]))
}

#[test]
fn testRecomputeKeepsOriginalValueOfFieldChangedAgain() {
    require_server!();
    let t = setup("UnitOfWorkTest::testRecomputeKeepsOriginalValueOfFieldChangedAgain");
    let uow = t.dm.get_unit_of_work();
    let user = new_user();
    set(&user, "username", "original");
    uow.persist(&user).unwrap();
    commit(&t);

    set(&user, "username", "changed");
    uow.compute_change_sets().unwrap();

    set(&user, "username", "changed again");
    uow.recompute_single_document_change_set(&t.dm.get_class_metadata(USER).unwrap(), &user)
        .unwrap();

    assert!(pair("original", "changed again").identical(&change(&t, &user, "username")));
}

#[test]
fn testComputeChangeSetsKeepsOriginalValueOfFieldChangedAgain() {
    require_server!();
    let t = setup("UnitOfWorkTest::testComputeChangeSetsKeepsOriginalValue");
    let uow = t.dm.get_unit_of_work();
    let user = new_user();
    set(&user, "username", "original");
    uow.persist(&user).unwrap();
    commit(&t);

    set(&user, "username", "changed");
    uow.compute_change_sets().unwrap();

    set(&user, "username", "changed again");
    uow.compute_change_sets().unwrap();

    assert!(pair("original", "changed again").identical(&change(&t, &user, "username")));
}

#[test]
fn testRecomputeKeepsOriginalValueOfReplacedCollection() {
    require_server!();
    let t = setup("UnitOfWorkTest::testRecomputeKeepsOriginalValueOfReplacedCollection");
    let uow = t.dm.get_unit_of_work();
    let user = new_user();
    append(&user, "phonenumbers", new_phonenumber("111"));
    uow.persist(&user).unwrap();
    commit(&t);

    let original_phonenumbers = get(&user, "phonenumbers");
    set(
        &user,
        "phonenumbers",
        array_collection([new_phonenumber("222")]),
    );
    uow.compute_change_sets().unwrap();

    // A listener, such as a timestampable one, changes another field and recomputes the change set
    set(&user, "username", "changed in listener");
    uow.recompute_single_document_change_set(&t.dm.get_class_metadata(USER).unwrap(), &user)
        .unwrap();

    let change_set = change(&t, &user, "phonenumbers");
    assert_same(
        original_phonenumbers.as_object().unwrap(),
        index(&change_set, 0).as_object().unwrap(),
    );
    assert_same(
        get(&user, "phonenumbers").as_object().unwrap(),
        index(&change_set, 1).as_object().unwrap(),
    );
}

/// `$user->incrementCount($num)`.
fn increment_count(user: &Object, num: i64) {
    let count = match get(user, "count") {
        Value::Int(count) => count,
        _ => 0,
    };
    set(user, "count", count + num);
}

#[test]
fn testRecomputeUsesOriginalValueForIncrementDifference() {
    require_server!();
    let t = setup("UnitOfWorkTest::testRecomputeUsesOriginalValueForIncrementDifference");
    let uow = t.dm.get_unit_of_work();
    let user = new_user();
    uow.persist(&user).unwrap();
    commit(&t);

    increment_count(&user, 1);
    uow.compute_change_sets().unwrap();

    increment_count(&user, 2);
    set(&user, "username", "changed in listener");
    uow.recompute_single_document_change_set(&t.dm.get_class_metadata(USER).unwrap(), &user)
        .unwrap();

    commit(&t);
    let id = get(&user, "id");
    t.dm.clear().unwrap();

    let user = t.dm.find(USER, &id).unwrap().expect("the user");
    assert_eq!(USER, user.class());
    assert_eq!(Value::Int(3), get(&user, "count"));
}

#[test]
fn testCommitsInProgressIsUpdatedOnException() {
    let t = setup("UnitOfWorkTest::testCommitsInProgressIsUpdatedOnException");
    let events = t.dm.get_event_manager();
    events.add_event_subscriber(Arc::new(ExceptionThrowingListenerMock));
    let user = new_object(FORUM_USER);
    set(&user, "username", "12345");

    t.dm.persist(&user).unwrap();
    let (class, message) = thrown(t.dm.flush());
    assert_eq!(
        ("Exception", "This should not happen"),
        (&*class, &*message)
    );

    // Upstream reads the private property through a bound closure.
    let uow = format!("{:?}", t.dm.get_unit_of_work());
    assert!(uow.contains("commits_in_progress: 0"), "{uow}");
}

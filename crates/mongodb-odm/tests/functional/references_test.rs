//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReferencesTest.php
//!
//! The rows that query through the query builder or check that a collection
//! is not loaded yet are pending; the tests without the
//! `test` prefix check the same stored data through `find()`.

use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError};
use php2rs_doctrine_mongodb_odm::PersistentCollection;
use php2rs_doctrine_mongodb_odm::event::{self, DocumentNotFoundEventArgs};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, ReferenceOne, register_attributes,
};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::{Binary, ObjectId};

use crate::documents::{
    self, ACCOUNT, ADDRESS, DOCUMENT_WITH_UNMAPPED_PROPERTIES, GROUP, PROFILE, USER, new_group,
    new_phonenumber, new_user, set_account, test_case,
};
use crate::require_server;
use crate::support::{
    TestCase, append, assert_same, at, count, declare_class_info, flush_and_clear, get, index,
    is_lazy_object, is_uninitialized, new_object, object, set, thrown, unset,
};

const DOCUMENT_WITH_ARRAY_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithArrayReference";
const DOCUMENT_WITH_ARRAY_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithArrayId";
const DOCUMENT_WITH_MONGO_BIN_DATA_REFERENCE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithMongoBinDataReference";
const DOCUMENT_WITH_MONGO_BIN_DATA_ID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithMongoBinDataId";

/// A document whose identifier has the type `id_type`, and one that refers
/// to it.
fn declare_reference(document: &str, referenced: &str, id_type: &str) {
    documents::document(
        document,
        vec![
            documents::property("id", Id::default()),
            documents::property("referenceOne", ReferenceOne::target(referenced)),
        ],
    );
    let mut id = Id::strategy("none");
    id.field.options = php_array! { "type" => id_type };
    declare_class_info(
        ClassInfo::class(referenced)
            .property(PropertyInfo::new("id"))
            .property(PropertyInfo::typed("name", "string", false).no_default()),
    );
    register_attributes(
        ClassAttributes::new(referenced)
            .class(Document::default())
            .property("id", [id.into()])
            .property("name", [Field::default().into()]),
    );
}

/// Saves a `document` referring to a `referenced` with the identifier `id`,
/// then makes the stored reference point to `missing`: the document as found
/// again, and its reference.
fn refer_to_missing(
    t: &TestCase,
    document: &str,
    referenced: &str,
    id: Value,
    missing: Value,
) -> (Object, Value) {
    let test = new_object(document);
    let reference = new_object(referenced);
    set(&reference, "id", id);
    set(&test, "referenceOne", Value::Object(reference.clone()));
    t.dm.persist(&test).unwrap();
    t.dm.persist(&reference).unwrap();
    flush_and_clear(t);

    update_reference(t, &test, "referenceOne.$id", missing);

    let test =
        t.dm.find(document, &get(&test, "id"))
            .unwrap()
            .expect("the document");
    let reference = get(&test, "referenceOne");
    (test, reference)
}

/// `updateOne(['_id' => new ObjectId($document->id)], ['$set' => [$field => $id]])`.
fn update_reference(t: &TestCase, document: &Object, field: &str, id: Value) {
    let document_id = get(document, "id").to_php_string().unwrap();
    let document_id = ObjectId::parse(document_id.as_bytes()).unwrap().object();
    let mut set = PhpArray::new();
    set.insert(field, id);
    t.dm.get_document_collection(document.class())
        .unwrap()
        .update_one(
            &Value::Array(php_array! { "_id" => document_id }),
            &Value::Array(php_array! { "$set" => set }),
            &PhpArray::new(),
        )
        .unwrap();
}

/// A found user whose profile does not exist, and the profile.
fn user_with_missing_profile(t: &TestCase) -> (Object, Value) {
    let profile = new_object(PROFILE);
    let user = new_user();
    set(&user, "profile", Value::Object(profile.clone()));
    t.dm.persist(&profile).unwrap();
    t.dm.persist(&user).unwrap();
    flush_and_clear(t);

    let invalid_id = ObjectId::parse(b"abcdefabcdefabcdefabcdef").unwrap();
    update_reference(t, &user, "profile.$id", invalid_id.object());

    let user = find_again(t, &user);
    let profile = get(&user, "profile");
    (user, profile)
}

fn find_again(t: &TestCase, user: &Object) -> Object {
    t.dm.find(USER, &get(user, "id"))
        .unwrap()
        .expect("the user")
}

/// The stored user.
fn raw(t: &TestCase, user: &Object) -> Value {
    let id = get(user, "id").to_php_string().unwrap();
    let id = ObjectId::parse(id.as_bytes()).unwrap().object();
    t.dm.get_document_collection(USER)
        .unwrap()
        .find_one(&Value::Array(php_array! { "_id" => id }), &PhpArray::new())
        .unwrap()
}

fn is_initialized(collection: &Value) -> bool {
    object(collection)
        .call_method("isInitialized", &[])
        .expect("a PersistentCollection")
        .unwrap()
        .is_truthy()
}

#[test]
fn testFlushInitializesEmptyPersistentCollection() {
    require_server!();
    let t = test_case(
        "ReferencesTest::testFlushInitializesEmptyPersistentCollection",
        &[],
    );
    let user = new_user();
    t.dm.persist(&user).unwrap();
    flush_and_clear(&t);

    let user = find_again(&t, &user);
    append(&user, "groups", new_group("Group 1"));
    append(&user, "groups", new_group("Group 2"));

    t.dm.persist(&user).unwrap();
    t.dm.flush().unwrap();

    let groups = get(&user, "groups");
    let collection = PersistentCollection::of(&groups).expect("a PersistentCollection");
    assert!(
        is_initialized(&groups),
        "A flushed collection should be initialized"
    );
    assert_eq!(2, count(&groups));
    assert_eq!(2, collection.to_array().unwrap().len());
}

#[test]
fn testFlushInitializesNotEmptyPersistentCollection() {
    require_server!();
    let t = test_case(
        "ReferencesTest::testFlushInitializesNotEmptyPersistentCollection",
        &[],
    );
    let user = new_user();
    append(&user, "groups", new_group("Group"));
    t.dm.persist(&user).unwrap();
    flush_and_clear(&t);

    let user = find_again(&t, &user);
    append(&user, "groups", new_group("Group 1"));
    append(&user, "groups", new_group("Group 2"));

    t.dm.persist(&user).unwrap();
    t.dm.flush().unwrap();

    let groups = get(&user, "groups");
    let collection = PersistentCollection::of(&groups).expect("a PersistentCollection");
    assert!(
        is_initialized(&groups),
        "A flushed collection should be initialized"
    );
    assert_eq!(3, count(&groups));
    assert_eq!(3, collection.to_array().unwrap().len());
}

#[test]
fn testSortReferenceManyOwningSide() {
    require_server!();
    let t = test_case("ReferencesTest::testSortReferenceManyOwningSide", &[]);
    let user = new_user();
    append(&user, "groups", new_group("Group 1"));
    append(&user, "groups", new_group("Group 2"));
    t.dm.persist(&user).unwrap();
    flush_and_clear(&t);

    let user = find_again(&t, &user);
    let name = |groups: &Value, i: i64| get(object(&index(groups, i)), "name");

    let groups = get(&user, "sortedAscGroups");
    assert_eq!(2, count(&groups));
    assert_eq!(Value::from("Group 1"), name(&groups, 0));
    assert_eq!(Value::from("Group 2"), name(&groups, 1));

    set(object(&index(&groups, 1)), "name", "Group 2a");

    let groups = get(&user, "sortedDescGroups");
    assert_eq!(2, count(&groups));
    assert_eq!(Value::from("Group 2a"), name(&groups, 0));
    assert_eq!(Value::from("Group 1"), name(&groups, 1));
}

/// `testManyDeleteReference`.
#[test]
fn removing_the_owner_removes_its_cascaded_references() {
    require_server!();
    let t = test_case("many_delete_reference", &[]);
    let user = new_user();
    append(&user, "groups", new_group("Group 1"));
    append(&user, "groups", new_group("Group 2"));
    t.dm.persist(&user).unwrap();
    flush_and_clear(&t);

    let user = find_again(&t, &user);
    t.dm.remove(&user).unwrap();
    t.dm.flush().unwrap();

    let groups = t.dm.get_repository(GROUP).unwrap().find_all().unwrap();
    assert_eq!(0, groups.len());
}

/// `testLazyLoadReference`, the loaded values.
#[test]
fn a_reference_is_loaded() {
    require_server!();
    let t = test_case("a_reference_is_loaded", &[]);
    let user = new_user();
    let profile = new_object(PROFILE);
    set(&profile, "firstName", "Jonathan");
    set(&profile, "lastName", "Wage");
    set(&user, "profile", Value::Object(profile));
    t.dm.persist(&user).unwrap();
    flush_and_clear(&t);

    let user = find_again(&t, &user);
    let profile = get(&user, "profile");
    assert_eq!(PROFILE, object(&profile).class());
    assert_eq!(Value::from("Jonathan"), get(object(&profile), "firstName"));
    assert_eq!(Value::from("Wage"), get(object(&profile), "lastName"));
}

/// `testOneEmbedded`.
#[test]
fn an_embedded_document_added_by_an_update_is_stored() {
    require_server!();
    let t = test_case("one_embedded", &[]);
    let address = new_object(ADDRESS);
    set(&address, "address", "6512 Mercomatic Ct.");
    set(&address, "city", "Nashville");
    set(&address, "state", "TN");
    set(&address, "zipcode", "37209");
    let user = new_user();
    set(&user, "username", "jwage");
    t.dm.persist(&user).unwrap();
    t.dm.flush().unwrap();

    set(&user, "address", Value::Object(address));
    flush_and_clear(&t);

    let found = find_again(&t, &user);
    assert!(loose_equals(
        &get(&user, "address"),
        &get(&found, "address")
    ));
}

/// `testManyEmbedded`.
#[test]
fn embedded_documents_are_stored() {
    require_server!();
    let t = test_case("many_embedded", &[]);
    let user = new_user();
    append(&user, "phonenumbers", new_phonenumber("6155139185"));
    append(&user, "phonenumbers", new_phonenumber("6153303769"));
    t.dm.persist(&user).unwrap();
    flush_and_clear(&t);

    let found = find_again(&t, &user);
    let phonenumbers = |user: &Object| {
        Value::Array(
            PersistentCollection::of(&get(user, "phonenumbers"))
                .expect("a PersistentCollection")
                .to_array()
                .unwrap(),
        )
    };
    assert_eq!(2, count(&phonenumbers(&found)));
    assert!(loose_equals(&phonenumbers(&user), &phonenumbers(&found)));
}

/// `testOneReference`; and a circular reference leads to the same objects.
#[test]
fn circular_references_give_the_managed_documents() {
    require_server!();
    let t = test_case("one_reference", &[]);
    let account = new_object(ACCOUNT);
    set(&account, "name", "Test Account");
    let user = new_user();
    set_account(&user, &account);
    t.dm.persist(&user).unwrap();
    flush_and_clear(&t);
    assert!(!get(&account, "id").is_null());

    let user = find_again(&t, &user);
    let account = get(&user, "account");
    assert_eq!(Value::from("Test Account"), get(object(&account), "name"));
    assert_same(&user, object(&get(object(&account), "user")));
}

/// `testManyReference`.
#[test]
fn a_changed_collection_of_references_is_stored() {
    require_server!();
    let t = test_case("many_reference", &[]);
    let user = new_user();
    append(&user, "groups", new_group("Group 1"));
    append(&user, "groups", new_group("Group 2"));
    t.dm.persist(&user).unwrap();
    flush_and_clear(&t);

    let found = find_again(&t, &user);
    let groups = get(&found, "groups");
    unset(&groups, 0);
    set(object(&index(&groups, 1)), "name", "test");
    flush_and_clear(&t);

    let groups = get(&find_again(&t, &user), "groups");
    assert_eq!(1, count(&groups));
    assert_eq!(Value::from("test"), get(object(&index(&groups, 0)), "name"));
}

/// `testManyReferenceWithAddToSetStrategy`: the same reference is stored
/// once.
#[test]
fn add_to_set_stores_each_reference_once() {
    require_server!();
    let t = test_case("add_to_set", &[]);
    let user = new_user();
    let repeated = new_group("Group 1");
    append(&user, "uniqueGroups", repeated.clone());
    append(&user, "uniqueGroups", repeated);
    append(&user, "uniqueGroups", new_group("Group 2"));
    t.dm.persist(&user).unwrap();
    t.dm.flush().unwrap();
    assert_eq!(3, count(&get(&user, "uniqueGroups")));
    assert_eq!(2, count(&at(&raw(&t, &user), "uniqueGroups")));
    t.dm.clear().unwrap();

    let found = find_again(&t, &user);
    let groups = get(&found, "uniqueGroups");
    assert_eq!(2, count(&groups));
    unset(&groups, 0);
    set(object(&index(&groups, 1)), "name", "test");
    flush_and_clear(&t);

    let groups = get(&find_again(&t, &user), "uniqueGroups");
    assert_eq!(1, count(&groups));
    assert_eq!(Value::from("test"), get(object(&index(&groups, 0)), "name"));
}

#[test]
fn testDocumentNotFoundExceptionWithArrayId() {
    static ONCE: Once = Once::new();
    require_server!();
    ONCE.call_once(|| {
        declare_reference(
            DOCUMENT_WITH_ARRAY_REFERENCE,
            DOCUMENT_WITH_ARRAY_ID,
            "hash",
        );
    });
    let t = test_case(
        "ReferencesTest::testDocumentNotFoundExceptionWithArrayId",
        &[DOCUMENT_WITH_ARRAY_REFERENCE, DOCUMENT_WITH_ARRAY_ID],
    );
    let (_test, reference) = refer_to_missing(
        &t,
        DOCUMENT_WITH_ARRAY_REFERENCE,
        DOCUMENT_WITH_ARRAY_ID,
        Value::Array(php_array! { "identifier" => 1_i64 }),
        Value::Array(php_array! { "identifier" => 2_i64 }),
    );
    let reference = object(&reference);
    assert!(is_lazy_object(reference));
    let uow = t.dm.get_unit_of_work();
    let (class, message) = thrown(uow.initialize_object(reference));
    assert_eq!("Doctrine\\ODM\\MongoDB\\DocumentNotFoundException", class);
    assert_eq!(
        "The \"Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithArrayId\" document with \
         identifier {\"identifier\":2} could not be found.",
        message
    );
}

#[test]
fn testDocumentNotFoundExceptionWithObjectId() {
    require_server!();
    let t = test_case(
        "ReferencesTest::testDocumentNotFoundExceptionWithObjectId",
        &[],
    );
    let (_user, profile) = user_with_missing_profile(&t);
    let profile = object(&profile);
    assert!(is_lazy_object(profile));
    let uow = t.dm.get_unit_of_work();
    let (class, message) = thrown(uow.initialize_object(profile));
    assert_eq!("Doctrine\\ODM\\MongoDB\\DocumentNotFoundException", class);
    assert_eq!(
        "The \"Documents\\Profile\" document with identifier \"abcdefabcdefabcdefabcdef\" could \
         not be found.",
        message
    );
}

#[test]
fn testDocumentNotFoundExceptionWithMongoBinDataId() {
    static ONCE: Once = Once::new();
    require_server!();
    ONCE.call_once(|| {
        declare_reference(
            DOCUMENT_WITH_MONGO_BIN_DATA_REFERENCE,
            DOCUMENT_WITH_MONGO_BIN_DATA_ID,
            "bin",
        );
    });
    let t = test_case(
        "ReferencesTest::testDocumentNotFoundExceptionWithMongoBinDataId",
        &[
            DOCUMENT_WITH_MONGO_BIN_DATA_REFERENCE,
            DOCUMENT_WITH_MONGO_BIN_DATA_ID,
        ],
    );
    let invalid = Binary::new("testbindata", i64::from(Binary::TYPE_OLD_BINARY)).unwrap();
    let (_test, reference) = refer_to_missing(
        &t,
        DOCUMENT_WITH_MONGO_BIN_DATA_REFERENCE,
        DOCUMENT_WITH_MONGO_BIN_DATA_ID,
        Value::from("test"),
        invalid.object(),
    );
    let reference = object(&reference);
    assert!(is_lazy_object(reference));
    let uow = t.dm.get_unit_of_work();
    let (class, message) = thrown(uow.initialize_object(reference));
    assert_eq!("Doctrine\\ODM\\MongoDB\\DocumentNotFoundException", class);
    assert_eq!(
        "The \"Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithMongoBinDataId\" document \
         with identifier \"testbindata\" could not be found.",
        message
    );
}

/// The closure of `testDocumentNotFoundEvent()`, and its calls.
struct DocumentNotFoundListener {
    profile: Object,
    calls: AtomicUsize,
}

impl EventListener for DocumentNotFoundListener {
    fn call(&self, _event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        let args = (event_args as &dyn Any)
            .downcast_ref::<DocumentNotFoundEventArgs>()
            .expect("DocumentNotFoundEventArgs");
        assert!(!args.is_exception_disabled());
        assert_same(&self.profile, args.lifecycle().get_object());
        args.disable_exception(true);
        self.calls.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
}

#[test]
fn testDocumentNotFoundEvent() {
    require_server!();
    let t = test_case("ReferencesTest::testDocumentNotFoundEvent", &[]);
    let (_user, profile) = user_with_missing_profile(&t);
    let profile = object(&profile);
    let listener = Arc::new(DocumentNotFoundListener {
        profile: profile.clone(),
        calls: AtomicUsize::new(0),
    });
    let events = t.dm.get_event_manager();
    events.add_event_listener(
        &[event::DOCUMENT_NOT_FOUND],
        Arc::clone(&listener) as Arc<dyn EventListener>,
    );

    assert!(is_lazy_object(profile));
    t.dm.get_unit_of_work().initialize_object(profile).unwrap();
    assert_eq!(1, listener.calls.load(Ordering::Relaxed));
}

#[test]
fn testSkipInitializationForUnmappedProperties() {
    let t = test_case(
        "ReferencesTest::testSkipInitializationForUnmappedProperties",
        &[DOCUMENT_WITH_UNMAPPED_PROPERTIES],
    );
    let loaded_document =
        t.dm.get_reference(DOCUMENT_WITH_UNMAPPED_PROPERTIES, &Value::from("123"))
            .unwrap();
    assert_eq!(DOCUMENT_WITH_UNMAPPED_PROPERTIES, loaded_document.class());

    assert_eq!(Value::from("bar"), get(&loaded_document, "foo"));
    assert!(is_uninitialized(&t, &loaded_document));
}

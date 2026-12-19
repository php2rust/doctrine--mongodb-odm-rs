//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReferencesTest.php
//!
//! The rows that query through the query builder or check that a reference
//! or a collection is not loaded yet are pending; the tests without the
//! `test` prefix check the same stored data through `find()`.

use php_value::compare::loose_equals;
use php_value::{Object, PhpArray, Value, php_array};
use php2rust_doctrine_mongodb_odm::PersistentCollection;
use php2rust_mongodb::ext_mongodb::bson::ObjectId;

use crate::documents::{
    ACCOUNT, ADDRESS, GROUP, PROFILE, USER, new_group, new_phonenumber, new_user, set_account,
    test_case,
};
use crate::require_server;
use crate::support::{
    TestCase, append, assert_same, at, count, get, index, new_object, object, set, unset,
};

fn find_again(t: &TestCase, user: &Object) -> Object {
    t.dm.find(USER, &get(user, "id"))
        .unwrap()
        .expect("the user")
}

fn flush_and_clear(t: &TestCase) {
    t.dm.flush().unwrap();
    t.dm.clear().unwrap();
}

/// The stored user.
fn raw(t: &TestCase, user: &Object) -> Value {
    let id = get(user, "id").to_php_string().unwrap();
    let id = ObjectId::parse(id.as_bytes()).unwrap().object();
    t.dm.get_document_collection(USER)
        .unwrap()
        .find_one(
            &Value::Array(php_array! { "_id" => id }),
            &PhpArray::new(),
        )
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
    assert_eq!(2, collection.to_array().len());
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
    assert_eq!(3, collection.to_array().len());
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
                .to_array(),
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

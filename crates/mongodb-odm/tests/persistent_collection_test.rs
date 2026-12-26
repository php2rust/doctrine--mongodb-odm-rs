//! Upstream: doctrine/mongodb-odm tests/Tests/PersistentCollectionTest.php
//!
//! The rows that mock the wrapped collection or serialize a collection are
//! pending; the tests without the `test` prefix check the same methods on
//! real elements.

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Value};
use php2rs_doctrine_mongodb_odm::PersistentCollection;

use crate::support::assert_same;

/// `new stdClass()`.
fn new_std_class() -> Value {
    StdClass::object(PhpArray::new())
}

/// A data set: the indexes in `[$one, $two]` of the expected documents and
/// of the snapshot, and the changes made after it.
type Case = (
    &'static str,
    &'static [usize],
    &'static [usize],
    fn(&PersistentCollection, &Value, &Value),
);

fn check(cases: &[Case], changed: fn(&PersistentCollection) -> Vec<Object>) {
    for (case, expected, snapshot, callback) in cases {
        let items = [new_std_class(), new_std_class()];
        let collection = PersistentCollection::new(PhpArray::new(), PhpArray::new());
        for item in *snapshot {
            collection.add(items[*item].clone());
        }
        collection.take_snapshot();
        callback(&collection, &items[0], &items[1]);

        let actual = changed(&collection);
        assert_eq!(expected.len(), actual.len(), "{case}");
        for (expected, actual) in expected.iter().zip(&actual) {
            assert_same(items[*expected].as_object().unwrap(), actual);
        }
    }
}

fn change_order(collection: &PersistentCollection, one: &Value, two: &Value) {
    collection.remove_element(one);
    collection.remove_element(two);
    collection.add(two.clone());
    collection.add(one.clone());
}

#[test]
fn testGetDeletedDocuments() {
    check(
        &[
            ("sameItems", &[], &[0], |_, _, _| {}),
            ("added", &[], &[0], |collection, _, two| {
                collection.add(two.clone());
            }),
            ("removed", &[0], &[0, 1], |collection, one, _| {
                collection.remove_element(one);
            }),
            ("replaced", &[0], &[0], |collection, one, two| {
                collection.remove_element(one);
                collection.add(two.clone());
            }),
            ("removed2", &[1], &[0, 1], |collection, _, two| {
                collection.remove_element(two);
            }),
            ("orderChanged", &[], &[0, 1], change_order),
        ],
        PersistentCollection::get_deleted_documents,
    );
}

#[test]
fn testGetInsertedDocuments() {
    check(
        &[
            ("sameItems", &[], &[0], |_, _, _| {}),
            ("added", &[1], &[0], |collection, _, two| {
                collection.add(two.clone());
            }),
            ("replaced", &[1], &[0], |collection, one, two| {
                collection.remove_element(one);
                collection.add(two.clone());
            }),
            ("orderChanged", &[], &[0, 1], change_order),
        ],
        PersistentCollection::get_inserted_documents,
    );
}

fn loaded(elements: usize) -> Object {
    PersistentCollection::new(
        PhpArray::new(),
        PhpArray::list((0..elements).map(|_| new_std_class())),
    )
}

fn inner(collection: &Object) -> &PersistentCollection {
    collection
        .downcast_ref::<PersistentCollection>()
        .expect("a PersistentCollection")
}

/// `testOffsetExistsIsForwarded`, `testOffsetGetIsForwarded`.
#[test]
fn elements_are_read_as_array_elements() {
    let collection = loaded(1);
    let exists = |offset: i64| {
        collection
            .offset_exists(&Value::Int(offset))
            .expect("an ArrayAccess")
            .unwrap()
    };
    assert!(exists(0));
    assert!(!exists(1));
    let first = collection.offset_get(&Value::Int(0)).unwrap().unwrap();
    assert!(first.identical(&inner(&collection).get(&Key::Int(0))));
    assert!(!inner(&collection).is_dirty());
}

/// `testOffsetUnsetIsForwarded`, `testRemoveIsForwarded`.
#[test]
fn removing_an_element_makes_the_collection_dirty() {
    let collection = loaded(2);
    collection.offset_unset(&Value::Int(0)).unwrap().unwrap();
    assert!(inner(&collection).is_dirty());
    assert_eq!(1, inner(&collection).count());

    let collection = loaded(2);
    assert!(!inner(&collection).remove(&Key::Int(0)).is_null());
    assert!(inner(&collection).is_dirty());

    let collection = loaded(2);
    assert!(inner(&collection).remove(&Key::Int(7)).is_null());
    assert!(!inner(&collection).is_dirty(), "nothing was removed");
}

/// `testOffsetSetIsForwarded`.
#[test]
fn elements_are_added_and_set() {
    let collection = loaded(0);
    collection
        .offset_set(None, new_std_class())
        .unwrap()
        .unwrap();
    collection
        .offset_set(Some(&Value::Int(1)), new_std_class())
        .unwrap()
        .unwrap();
    inner(&collection).add(new_std_class());
    inner(&collection).set(Key::Int(9), new_std_class());
    let keys: Vec<Key> = inner(&collection).to_array().keys().cloned().collect();
    assert_eq!(
        vec![Key::Int(0), Key::Int(1), Key::Int(2), Key::Int(9)],
        keys
    );
    assert!(inner(&collection).is_dirty());
}

/// `testIsEmptyIsForwardedWhenCollectionIsInitialized`.
#[test]
fn a_cleared_collection_is_empty() {
    assert!(inner(&loaded(0)).is_empty());
    let collection = loaded(2);
    assert!(!inner(&collection).is_empty());
    inner(&collection).clear();
    assert!(inner(&collection).is_empty());
    assert!(inner(&collection).is_dirty());
    assert_eq!(2, inner(&collection).get_deleted_documents().len());
}

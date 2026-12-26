//! Upstream: doctrine/mongodb-odm tests/Tests/PersistentCollectionTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::constants::Registry;
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::serialize::{Classes, serialize, unserialize};
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_collections::Criteria;
use php2rs_doctrine_collections::object::ArrayCollectionObject;
use php2rs_doctrine_mongodb_odm::PersistentCollection;
use php2rs_doctrine_mongodb_odm::persistent_collection::allow_unserialize;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::ObjectId;

use crate::class_metadata_test_util::get_field_mapping;
use crate::documents::{new_user, test_case};
use crate::mock::Mock;
use crate::support::{TestCase, assert_same, thrown};

const MONGODB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";

/// `new stdClass()`.
fn new_std_class() -> Value {
    StdClass::object(PhpArray::new())
}

/// `new PersistentCollection(new ArrayCollection(), $this->dm, $this->uow)`.
fn new_collection(t: &TestCase) -> Arc<PersistentCollection> {
    PersistentCollection::new(ArrayCollectionObject::new(PhpArray::new()), &t.dm)
}

/// `unserialize(serialize($collection))`.
fn unserialized(collection: &Arc<PersistentCollection>) -> Value {
    let object: Object = collection.clone();
    let mut classes = Classes::new();
    classes.allow("stdClass");
    allow_unserialize(&mut classes, PersistentCollection::CLASS);
    let data = serialize(&Value::Object(object));
    unserialize(data.as_bytes(), &classes, &Registry::default()).expect("a value")
}

fn collection_of(value: &Value) -> &PersistentCollection {
    PersistentCollection::of(value).expect("a PersistentCollection")
}

/// `$collection->setOwner(new User(), $class->getFieldMapping($field))`.
fn set_user(t: &TestCase, collection: &PersistentCollection, owner: &Object, field: &str) {
    let class = t.dm.get_class_metadata("Documents\\User").unwrap();
    let mapping = class.read().get_field_mapping(field).unwrap().clone();
    collection.set_owner(owner, mapping);
}

/// `getMockCollection()`.
fn mock() -> Mock {
    Mock::new(
        "Doctrine\\Common\\Collections\\Collection",
        &["ArrayAccess"],
    )
}

#[test]
fn testSlice() {
    let t = TestCase::new("slice", &[]);
    let (start, limit) = (Value::Int(0), Value::Int(25));
    let (collection, calls) = mock().returns("slice", PhpArray::new()).build();
    let collection: Object = PersistentCollection::new(collection, &t.dm);
    collection
        .call_method("slice", &[start.clone(), limit.clone()])
        .unwrap()
        .unwrap();
    let calls = calls.calls("slice");
    assert_eq!(1, calls.len());
    assert!(calls[0][0].identical(&start) && calls[0][1].identical(&limit));
}

#[test]
fn testExceptionForGetTypeClassWithoutDocumentManager() {
    let t = TestCase::new("type_class_without_manager", &[]);
    let unserialized = unserialized(&new_collection(&t));
    let owner = new_std_class();
    let unserialized = collection_of(&unserialized);
    unserialized.set_owner(
        owner.as_object().unwrap(),
        get_field_mapping(php_array! { "targetDocument" => "stdClass" }),
    );
    assert_eq!(
        (
            MONGODB_EXCEPTION.to_owned(),
            "No DocumentManager is associated with this PersistentCollection, please set one using setDocumentManager method.".to_owned(),
        ),
        thrown(unserialized.get_type_class())
    );
}

#[test]
fn testExceptionForGetTypeClassWithoutMapping() {
    let t = TestCase::new("type_class_without_mapping", &[]);
    let unserialized = unserialized(&new_collection(&t));
    let unserialized = collection_of(&unserialized);
    unserialized.set_document_manager(&t.dm);
    assert_eq!(
        (
            MONGODB_EXCEPTION.to_owned(),
            "No mapping is associated with this PersistentCollection, please set one using setOwner method.".to_owned(),
        ),
        thrown(unserialized.get_type_class())
    );
}

#[test]
fn testGetTypeClassWorksAfterUnserialization() {
    let t = test_case("type_class_after_unserialization", &[]);
    let unserialized = unserialized(&new_collection(&t));
    let unserialized = collection_of(&unserialized);
    let owner = new_user();
    set_user(&t, unserialized, &owner, "phonebooks");
    unserialized.set_document_manager(&t.dm);
    assert_eq!(
        "Documents\\Phonebook",
        unserialized.get_type_class().unwrap().name()
    );
}

#[test]
fn testMongoDataIsPreservedDuringSerialization() {
    let t = test_case("mongo_data_serialization", &[]);
    let reference = || php_array! { "$ref" => "group", "$id" => ObjectId::generate().object() };
    let collection = new_collection(&t);
    collection.set_mongo_data(PhpArray::list([
        Value::from(reference()),
        Value::from(reference()),
    ]));

    let unserialized = unserialized(&collection);
    let unserialized = collection_of(&unserialized);
    let owner = new_user();
    set_user(&t, unserialized, &owner, "groups");
    unserialized.set_document_manager(&t.dm);

    assert_eq!(2, unserialized.get_mongo_data().len());
}

#[test]
fn testSnapshotIsPreservedDuringSerialization() {
    let t = test_case("snapshot_serialization", &[]);
    let collection = new_collection(&t);
    collection.add(new_std_class()).unwrap();
    collection.take_snapshot().unwrap();

    assert_eq!(1, collection.get_snapshot().len());
    assert!(!collection.is_dirty().unwrap());
    assert_eq!(1, collection.unwrapped().unwrap().len());

    let unserialized = unserialized(&collection);
    let unserialized = collection_of(&unserialized);
    let owner = new_user();
    set_user(&t, unserialized, &owner, "groups");
    unserialized.set_document_manager(&t.dm);

    assert_eq!(1, unserialized.get_snapshot().len());
    assert!(!unserialized.is_dirty().unwrap());
    assert_eq!(1, unserialized.unwrapped().unwrap().len());
}

/// A data set: the indexes in `[$one, $two]` of the expected documents and
/// of the snapshot, and the changes made after it.
type Case = (
    &'static str,
    &'static [usize],
    &'static [usize],
    fn(&PersistentCollection, &Value, &Value),
);

fn check(cases: &[Case], changed: fn(&PersistentCollection) -> Result<Vec<Object>, Thrown>) {
    let t = TestCase::new("persistent_collection_diff", &[]);
    for (case, expected, snapshot, callback) in cases {
        let items = [new_std_class(), new_std_class()];
        let collection = new_collection(&t);
        for item in *snapshot {
            collection.add(items[*item].clone()).unwrap();
        }
        collection.take_snapshot().unwrap();
        callback(&collection, &items[0], &items[1]);

        let actual = changed(&collection).unwrap();
        assert_eq!(expected.len(), actual.len(), "{case}");
        for (expected, actual) in expected.iter().zip(&actual) {
            assert_same(items[*expected].as_object().unwrap(), actual);
        }
    }
}

fn change_order(collection: &PersistentCollection, one: &Value, two: &Value) {
    collection.remove_element(one).unwrap();
    collection.remove_element(two).unwrap();
    collection.add(two.clone()).unwrap();
    collection.add(one.clone()).unwrap();
}

#[test]
fn testGetDeletedDocuments() {
    check(
        &[
            ("sameItems", &[], &[0], |_, _, _| {}),
            ("added", &[], &[0], |collection, _, two| {
                collection.add(two.clone()).unwrap();
            }),
            ("removed", &[0], &[0, 1], |collection, one, _| {
                collection.remove_element(one).unwrap();
            }),
            ("replaced", &[0], &[0], |collection, one, two| {
                collection.remove_element(one).unwrap();
                collection.add(two.clone()).unwrap();
            }),
            ("removed2", &[1], &[0, 1], |collection, _, two| {
                collection.remove_element(two).unwrap();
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
                collection.add(two.clone()).unwrap();
            }),
            ("replaced", &[1], &[0], |collection, one, two| {
                collection.remove_element(one).unwrap();
                collection.add(two.clone()).unwrap();
            }),
            ("orderChanged", &[], &[0, 1], change_order),
        ],
        PersistentCollection::get_inserted_documents,
    );
}

/// A persistent collection of this mock.
fn forwarding(t: &TestCase, mock: Mock) -> (Object, Arc<Mock>) {
    let (collection, calls) = mock.build();
    (PersistentCollection::new(collection, &t.dm), calls)
}

fn inner(collection: &Object) -> &PersistentCollection {
    PersistentCollection::from_object(collection).expect("a PersistentCollection")
}

#[test]
fn testOffsetExistsIsForwarded() {
    let t = TestCase::new("offset_exists", &[]);
    let (collection, mock) = forwarding(&t, mock().returns("offsetExists", false));
    assert!(!collection.offset_exists(&Value::Int(0)).unwrap().unwrap());
    assert_eq!(1, mock.calls("offsetExists").len());
}

#[test]
fn testOffsetGetIsForwarded() {
    let t = TestCase::new("offset_get", &[]);
    let object = new_std_class();
    let (collection, mock) = forwarding(&t, mock().returns("offsetGet", object.clone()));
    let actual = collection.offset_get(&Value::Int(0)).unwrap().unwrap();
    assert!(object.identical(&actual));
    assert_eq!(1, mock.calls("offsetGet").len());
}

#[test]
fn testOffsetUnsetIsForwarded() {
    let t = TestCase::new("offset_unset", &[]);
    let (collection, mock) = forwarding(&t, mock());
    collection.offset_unset(&Value::Int(0)).unwrap().unwrap();
    assert!(inner(&collection).is_dirty().unwrap());
    assert_eq!(1, mock.calls("offsetUnset").len());
}

#[test]
fn testRemoveIsForwarded() {
    let t = TestCase::new("remove_forwarded", &[]);
    let (collection, mock) = forwarding(&t, mock().returns("remove", 2_i64));
    inner(&collection).remove(&Key::Int(0)).unwrap();
    assert!(inner(&collection).is_dirty().unwrap());
    assert_eq!(1, mock.calls("remove").len());
}

#[test]
fn testOffsetSetIsForwarded() {
    let t = TestCase::new("offset_set", &[]);
    let (collection, mock) = forwarding(&t, mock());
    collection
        .offset_set(None, new_std_class())
        .unwrap()
        .unwrap();
    collection
        .offset_set(Some(&Value::Int(1)), new_std_class())
        .unwrap()
        .unwrap();
    assert_eq!(2, mock.calls("offsetSet").len());
    inner(&collection).add(new_std_class()).unwrap();
    assert_eq!(1, mock.calls("add").len());
    inner(&collection)
        .set(&Key::Int(3), new_std_class())
        .unwrap();
    assert_eq!(1, mock.calls("set").len());
}

#[test]
fn testIsEmptyIsForwardedWhenCollectionIsInitialized() {
    let t = TestCase::new("is_empty_initialized", &[]);
    let (collection, mock) = forwarding(&t, mock().returns("isEmpty", true));
    inner(&collection).set_initialized(true);
    assert!(inner(&collection).is_empty().unwrap());
    assert_eq!(1, mock.calls("isEmpty").len());
}

#[test]
fn testIsEmptyUsesCountWhenCollectionIsNotInitialized() {
    let t = TestCase::new("is_empty_not_initialized", &[]);
    let (collection, mock) = forwarding(&t, mock().returns("count", 0_i64));
    inner(&collection).set_initialized(false);
    assert!(inner(&collection).is_empty().unwrap());
    assert_eq!(0, mock.calls("isEmpty").len());
    assert_eq!(1, mock.calls("count").len());
}

/// The collection inside is a real one here: the criteria are not a PHP
/// object that a mock could receive.
#[test]
fn testMatchingIsForwarded() {
    let t = TestCase::new("matching", &[]);
    let object = |value: &str| Value::from(php_array! { "field" => value });
    let elements = PhpArray::list([object("other"), object("value")]);
    let collection = PersistentCollection::new(ArrayCollectionObject::new(elements.clone()), &t.dm);
    let mut criteria = Criteria::create();
    criteria.r#where(Criteria::expr().eq("field", "value"));

    let result = collection.matching(&criteria).unwrap().to_array();

    assert_eq!(1, result.len());
    let expected = elements.get(&Key::Int(1)).unwrap();
    assert!(result.values().next().unwrap().identical(expected));
}

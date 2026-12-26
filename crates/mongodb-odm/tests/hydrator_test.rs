//! Upstream: doctrine/mongodb-odm tests/Tests/HydratorTest.php
//!
//! The rows about a collection element of the wrong type are pending: the
//! port does not check the elements.

use std::sync::Once;

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::datetime::{DateTime, DateTimeImmutable, TimeZone};
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::PersistentCollection;
use php2rs_doctrine_mongodb_odm::hydrator::hydrate;
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    EmbedMany, EmbedOne, Field, Id, ReferenceMany, ReferenceOne,
};
use php2rs_doctrine_mongodb_odm::unit_of_work::Hints;

use crate::documents::{document, embedded_document, property, string, with_default};
use crate::require_server;
use crate::support::{TestCase, get, index, is_lazy_object, new_object, object, thrown};

const USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureUser";
const REFERENCE_ONE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureReferenceOne";
const REFERENCE_MANY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureReferenceMany";
const EMBED_ONE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureEmbedOne";
const EMBED_MANY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\HydrationClosureEmbedMany";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut title = Field::typed("string");
        title.field.nullable = true;
        let list =
            |name, attribute| with_default((name, Value::Null, vec![attribute]), PhpArray::new());
        document(
            USER,
            vec![
                property("id", Id::default()),
                with_default(property("title", title), "Mr."),
                string("name"),
                property("birthdate", Field::typed("date")),
                property("referenceOne", ReferenceOne::target(REFERENCE_ONE)),
                list(
                    "referenceMany",
                    ReferenceMany::target(REFERENCE_MANY).into(),
                ),
                property("embedOne", EmbedOne::target(EMBED_ONE)),
                list("embedMany", EmbedMany::target(EMBED_MANY).into()),
            ],
        );
        for class in [REFERENCE_ONE, REFERENCE_MANY] {
            document(class, vec![property("id", Id::default()), string("name")]);
        }
        for class in [EMBED_ONE, EMBED_MANY] {
            embedded_document(class, vec![string("name")]);
        }
    });
    TestCase::new(
        test,
        &[USER, REFERENCE_ONE, REFERENCE_MANY, EMBED_ONE, EMBED_MANY],
    )
}

fn is_persistent_collection(value: &Value) -> bool {
    PersistentCollection::of(value).is_some()
}

/// `new DateTime('1961-01-01')`.
fn birthdate() -> Value {
    DateTime::object(DateTimeImmutable::from_timestamp(
        -283_996_800,
        0,
        TimeZone::Offset(0),
    ))
}

fn name(value: &Value) -> Value {
    get(object(value), "name")
}

#[test]
fn testHydrator() {
    require_server!();
    let t = setup("HydratorTest::testHydrator");
    let reference = |id: &str| Value::Array(php_array! { "$id" => id });
    let embedded = || Value::Array(php_array! { "name" => "jon" });

    let user = new_object(USER);
    let data = php_array! {
        "_id" => 1_i64,
        "title" => Value::Null,
        "name" => "jon",
        "birthdate" => birthdate(),
        "referenceOne" => reference("1"),
        "referenceMany" => PhpArray::list([reference("1"), reference("2")]),
        "embedOne" => embedded(),
        "embedMany" => PhpArray::list([embedded()]),
    };
    hydrate(&t.dm, &user, &data, &Hints::default()).unwrap();

    assert!(loose_equals(&Value::Int(1), &get(&user, "id")));
    assert!(get(&user, "title").is_null());
    assert_eq!(Value::from("jon"), get(&user, "name"));
    assert!(
        object(&get(&user, "birthdate"))
            .downcast_ref::<DateTime>()
            .is_some()
    );
    let reference_one = get(&user, "referenceOne");
    assert_eq!(REFERENCE_ONE, object(&reference_one).class());
    assert!(is_lazy_object(object(&reference_one)));
    let reference_many = get(&user, "referenceMany");
    assert!(is_persistent_collection(&reference_many));
    assert!(is_lazy_object(object(&index(&reference_many, 0))));
    assert!(is_lazy_object(object(&index(&reference_many, 1))));
    let embed_one = get(&user, "embedOne");
    assert_eq!(EMBED_ONE, object(&embed_one).class());
    let embed_many = get(&user, "embedMany");
    assert!(is_persistent_collection(&embed_many));
    assert_eq!(Value::from("jon"), name(&embed_one));
    assert_eq!(Value::from("jon"), name(&index(&embed_many, 0)));
}

#[test]
fn testHydrateProxyWithMissingAssociations() {
    let t = setup("HydratorTest::testHydrateProxyWithMissingAssociations");
    let user = t.dm.get_reference(USER, &Value::Int(1)).unwrap();
    assert!(is_lazy_object(&user));

    let data = php_array! { "_id" => 1_i64, "title" => Value::Null, "name" => "jon" };
    hydrate(&t.dm, &user, &data, &Hints::default()).unwrap();

    assert!(loose_equals(&Value::Int(1), &get(&user, "id")));
    assert!(get(&user, "title").is_null());
    assert_eq!(Value::from("jon"), get(&user, "name"));
    assert!(get(&user, "birthdate").is_null());
    assert!(get(&user, "referenceOne").is_null());
    assert!(is_persistent_collection(&get(&user, "referenceMany")));
    assert!(get(&user, "embedOne").is_null());
    assert!(is_persistent_collection(&get(&user, "embedMany")));
}

#[test]
fn testReadOnly() {
    let t = setup("HydratorTest::testReadOnly");
    let embedded = || Value::Array(php_array! { "name" => "maciej" });
    let user = new_object(USER);
    let data = php_array! {
        "_id" => 1_i64,
        "name" => "maciej",
        "birthdate" => birthdate(),
        "embedOne" => embedded(),
        "embedMany" => PhpArray::list([embedded()]),
    };
    let hints = Hints {
        read_only: true,
        ..Hints::default()
    };
    hydrate(&t.dm, &user, &data, &hints).unwrap();

    let in_identity_map = |document: &Object| {
        t.dm.get_unit_of_work()
            .is_in_identity_map(document)
            .unwrap()
    };
    assert!(!in_identity_map(&user));
    assert!(!in_identity_map(object(&get(&user, "embedOne"))));
    assert!(!in_identity_map(object(&index(
        &get(&user, "embedMany"),
        0
    ))));
}

/// Hydrates a user whose association `field` is a string.
fn assert_wrong_type(test: &str, field: &str) {
    let t = setup(test);
    let user = new_object(USER);
    let mut data = php_array! { "_id" => 1_i64 };
    data.insert(field, Value::from("jon"));
    let (class, message) = thrown(hydrate(&t.dm, &user, &data, &Hints::default()));
    assert_eq!("Doctrine\\ODM\\MongoDB\\Hydrator\\HydratorException", class);
    assert_eq!(
        format!(
            "Expected association for field \"{field}\" in document of type \"{USER}\" to be of \
             type \"array\", \"string\" received."
        ),
        message
    );
}

#[test]
fn testEmbedOneWithWrongType() {
    assert_wrong_type("HydratorTest::testEmbedOneWithWrongType", "embedOne");
}

#[test]
fn testEmbedManyWithWrongType() {
    assert_wrong_type("HydratorTest::testEmbedManyWithWrongType", "embedMany");
}

#[test]
fn testReferenceOneWithWrongType() {
    assert_wrong_type(
        "HydratorTest::testReferenceOneWithWrongType",
        "referenceOne",
    );
}

#[test]
fn testReferenceManyWithWrongType() {
    assert_wrong_type(
        "HydratorTest::testReferenceManyWithWrongType",
        "referenceMany",
    );
}

//! The documents of zenstruck/foundry's own Mongo tests, with the calls
//! its persistence strategy makes.
//!
//! Upstream: none

use std::sync::Once;

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::datetime::{DateTime, DateTimeImmutable, TimeZone};
use php2rs_compatibility_tools::value::object::EnumCase;
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpString, Value, php_array};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, EmbedMany, EmbedOne, EmbeddedDocument, Field, Id, MappedSuperclass,
    ReferenceOne, register_attributes,
};
use php2rs_doctrine_mongodb_odm::types;
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo, class_info};

use crate::array_collection::array_collection;
use crate::require_server;
use crate::support::{
    TestCase, append, assert_same, at, count, declare_class_info, get, index, new_object, object,
    set,
};

const BASE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\Base";
const GENERIC_MODEL: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\GenericModel";
const GENERIC_DOCUMENT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\GenericDocument";
const EMBEDDABLE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\Embeddable";
const WITH_EMBEDDABLE: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\WithEmbeddableDocument";
const WITH_READONLY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\DocumentWithReadonly";
const WITH_UID: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\DocumentWithUid";
const WITH_ENUM_ARRAYS: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\WithEnumArraysDocument";
const FOR_EVENTS: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\DocumentForDoctrineEvents";
const WITH_RELATION: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\DocumentWithListenedRelation";
const STRING_ENUM: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\StringBackedEnum";
const INT_ENUM: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\IntBackedEnum";

const DOCUMENTS: [&str; 10] = [
    BASE,
    GENERIC_MODEL,
    GENERIC_DOCUMENT,
    EMBEDDABLE,
    WITH_EMBEDDABLE,
    WITH_READONLY,
    WITH_UID,
    WITH_ENUM_ARRAYS,
    FOR_EVENTS,
    WITH_RELATION,
];

/// `#[Id(type: 'int', strategy: 'INCREMENT')]`.
fn increment_id() -> Id {
    let mut id = Id::strategy("INCREMENT");
    id.field.r#type = Some("int".to_owned());
    id
}

fn nullable(type_name: &str, enum_type: Option<&str>) -> Field {
    let mut field = Field::typed(type_name);
    field.field.nullable = true;
    field.enum_type = enum_type.map(str::to_owned);
    field
}

fn enums(type_name: &str, enum_type: &str) -> Field {
    Field {
        enum_type: Some(enum_type.to_owned()),
        ..Field::typed(type_name)
    }
}

fn declare_documents() {
    let case = |class: &str, name: &str, value: Value| EnumCase::new(class, name, Some(value));
    declare_class_info(ClassInfo::enumeration(
        STRING_ENUM,
        vec![
            case(STRING_ENUM, "EAST", Value::from("E")).object(),
            case(STRING_ENUM, "WEST", Value::from("W")).object(),
        ],
    ));
    declare_class_info(ClassInfo::enumeration(
        INT_ENUM,
        vec![
            case(INT_ENUM, "ONE", Value::Int(1)).object(),
            case(INT_ENUM, "TWO", Value::Int(2)).object(),
        ],
    ));
    declare_class_info(
        ClassInfo::class(BASE)
            .abstract_class()
            .property(PropertyInfo::typed("id", "int", true).default_value(Value::Null)),
    );
    register_attributes(
        ClassAttributes::new(BASE)
            .class(MappedSuperclass::default())
            .property("id", [increment_id().into()]),
    );
    declare_generic_document();
    declare_embeddables();
    declare_others();
}

fn declare_generic_document() {
    let null =
        |name: &str, ty: &str| PropertyInfo::typed(name, ty, true).default_value(Value::Null);
    declare_class_info(
        ClassInfo::class(GENERIC_MODEL)
            .abstract_class()
            .property(null("id", "int"))
            .property(null("dateMutable", "DateTime"))
            .property(null("bool", "bool"))
            .property(null("float", "float"))
            .property(null("stringEnum", STRING_ENUM))
            .property(null("intEnum", INT_ENUM))
            .property(null("prop1", "string"))
            .property(PropertyInfo::typed("propInteger", "int", false).default_value(Value::Int(0)))
            .property(null("date", "DateTimeImmutable")),
    );
    register_attributes(
        ClassAttributes::new(GENERIC_MODEL)
            .class(MappedSuperclass::default())
            .property("id", [increment_id().into()])
            .property("dateMutable", [nullable("date", None).into()])
            .property("bool", [nullable("bool", None).into()])
            .property("float", [nullable("float", None).into()])
            .property("stringEnum", [nullable("string", Some(STRING_ENUM)).into()])
            .property("intEnum", [nullable("int", Some(INT_ENUM)).into()])
            .property("prop1", [Field::typed("string").into()])
            .property("propInteger", [Field::typed("int").into()])
            .property("date", [nullable("date_immutable", None).into()]),
    );
    declare_class_info(ClassInfo::class(GENERIC_DOCUMENT).extends(GENERIC_MODEL));
    register_attributes(ClassAttributes::new(GENERIC_DOCUMENT).class(Document::default()));
}

fn declare_embeddables() {
    declare_class_info(
        ClassInfo::class(EMBEDDABLE)
            .property(PropertyInfo::typed("prop1", "string", false).no_default()),
    );
    register_attributes(
        ClassAttributes::new(EMBEDDABLE)
            .class(EmbeddedDocument)
            .property("prop1", [Field::typed("string").into()]),
    );
    declare_class_info(
        ClassInfo::class(WITH_EMBEDDABLE)
            .extends(BASE)
            .property(PropertyInfo::typed("embeddable", EMBEDDABLE, false).no_default())
            .property(
                PropertyInfo::typed(
                    "embeddables",
                    "Doctrine\\Common\\Collections\\Collection",
                    false,
                )
                .no_default(),
            ),
    );
    register_attributes(
        ClassAttributes::new(WITH_EMBEDDABLE)
            .class(Document::default())
            .property("embeddable", [EmbedOne::target(EMBEDDABLE).into()])
            .property("embeddables", [EmbedMany::target(EMBEDDABLE).into()]),
    );
    let readonly = |name: &str, ty: &str| PropertyInfo::typed(name, ty, false).readonly();
    declare_class_info(
        ClassInfo::class(WITH_READONLY)
            .extends(BASE)
            .property(readonly("prop", "int").no_default())
            .property(readonly("embedded", EMBEDDABLE).no_default())
            .property(readonly("date", "DateTimeImmutable").no_default()),
    );
    register_attributes(
        ClassAttributes::new(WITH_READONLY)
            .class(Document::default())
            .property("prop", [Field::default().into()])
            .property("embedded", [EmbedOne::target(EMBEDDABLE).into()])
            .property("date", [Field::default().into()]),
    );
}

fn declare_others() {
    declare_class_info(
        ClassInfo::class(WITH_UID)
            .property(PropertyInfo::typed("id", "string", false).no_default()),
    );
    let mut uid = Id::strategy("NONE");
    uid.field.r#type = Some("bin_uuid".to_owned());
    register_attributes(
        ClassAttributes::new(WITH_UID)
            .class(Document::default())
            .property("id", [uid.into()]),
    );
    let empty = |name: &str| {
        PropertyInfo::typed(name, "array", false).default_value(Value::Array(PhpArray::new()))
    };
    declare_class_info(
        ClassInfo::class(WITH_ENUM_ARRAYS)
            .extends(BASE)
            .property(empty("stringEnums"))
            .property(empty("intEnums")),
    );
    register_attributes(
        ClassAttributes::new(WITH_ENUM_ARRAYS)
            .class(Document::default())
            .property("stringEnums", [enums("collection", STRING_ENUM).into()])
            .property("intEnums", [enums("hash", INT_ENUM).into()]),
    );
    let named = |class: &str| {
        ClassInfo::class(class)
            .property(PropertyInfo::typed("id", "int", true).default_value(Value::Null))
            .property(PropertyInfo::typed("name", "string", false).no_default())
    };
    let named_attributes = |class: &str| {
        ClassAttributes::new(class)
            .class(Document::default())
            .property("id", [increment_id().into()])
            .property("name", [Field::typed("string").into()])
    };
    declare_class_info(named(FOR_EVENTS));
    register_attributes(named_attributes(FOR_EVENTS));
    declare_class_info(
        named(WITH_RELATION)
            .property(PropertyInfo::typed("listened", FOR_EVENTS, true).default_value(Value::Null)),
    );
    let mut listened = ReferenceOne::target(FOR_EVENTS);
    listened.0.cascade = Value::Array(PhpArray::list([Value::from("persist")]));
    register_attributes(named_attributes(WITH_RELATION).property("listened", [listened.into()]));
}

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(declare_documents);
    TestCase::new(test, &DOCUMENTS)
}

/// The case of an enum, the same instance everywhere.
fn enum_case(class: &str, number: usize) -> Value {
    Value::Object(class_info(class).expect("an enum").cases()[number].clone())
}

const fn date() -> DateTimeImmutable {
    DateTimeImmutable::from_timestamp(1_600_000_000, 0, TimeZone::Offset(0))
}

/// `new GenericDocument($prop1)`.
fn new_generic(prop1: &str) -> Object {
    let document = new_object(GENERIC_DOCUMENT);
    set(&document, "prop1", prop1);
    document
}

/// `new Embeddable($prop1)`.
fn new_embeddable(prop1: &str) -> Value {
    let embeddable = new_object(EMBEDDABLE);
    set(&embeddable, "prop1", prop1);
    Value::Object(embeddable)
}

fn save(t: &TestCase, document: &Object) {
    t.dm.persist(document).unwrap();
    t.dm.flush().unwrap();
}

/// Saves, clears and finds the document again.
fn reload(t: &TestCase, document: &Object) -> Object {
    save(t, document);
    t.dm.clear().unwrap();
    t.dm.find(document.class(), &get(document, "id"))
        .unwrap()
        .expect("the document")
}

/// `date->format('U.u')` of a date property.
fn timestamp(value: &Value) -> i64 {
    let date = object(value);
    types::date_of(&**date).expect("a date").timestamp()
}

#[test]
fn generic_documents_keep_every_field() {
    require_server!();
    let t = setup("foundry_generic_document");
    let document = new_generic("value");
    set(&document, "dateMutable", DateTime::object(date()));
    set(&document, "bool", true);
    set(&document, "float", 1.5_f64);
    set(&document, "stringEnum", enum_case(STRING_ENUM, 0));
    set(&document, "intEnum", enum_case(INT_ENUM, 1));
    set(&document, "propInteger", 7_i64);
    set(&document, "date", date().object());

    let found = reload(&t, &document);
    assert_eq!(Value::Int(1), get(&found, "id"), "the INCREMENT strategy");
    assert_eq!(Value::Bool(true), get(&found, "bool"));
    assert_eq!(Value::Float(1.5), get(&found, "float"));
    assert_eq!(Value::from("value"), get(&found, "prop1"));
    assert_eq!(Value::Int(7), get(&found, "propInteger"));
    for (field, class) in [("dateMutable", "DateTime"), ("date", "DateTimeImmutable")] {
        let value = get(&found, field);
        assert_eq!(class, object(&value).class());
        assert_eq!(1_600_000_000, timestamp(&value));
    }
    assert!(enum_case(STRING_ENUM, 0).identical(&get(&found, "stringEnum")));
    assert!(enum_case(INT_ENUM, 1).identical(&get(&found, "intEnum")));

    let next = new_generic("next");
    let next = reload(&t, &next);
    assert_eq!(Value::Int(2), get(&next, "id"));
    for field in [
        "dateMutable",
        "bool",
        "float",
        "stringEnum",
        "intEnum",
        "date",
    ] {
        assert!(get(&next, field).is_null(), "{field}");
    }
}

/// `MongoPersistenceStrategy::hasChanges()`.
#[test]
fn changes_are_seen_before_the_flush() {
    require_server!();
    let t = setup("foundry_has_changes");
    let document = new_generic("before");
    save(&t, &document);
    let uow = t.dm.get_unit_of_work();
    let has_changes = || {
        let metadata = t.dm.get_class_metadata(GENERIC_DOCUMENT).unwrap();
        uow.compute_change_set(&metadata, &document).unwrap();
        !uow.get_document_change_set(&document).is_empty()
    };
    assert!(!has_changes());

    set(&document, "prop1", "after");
    assert!(has_changes());
    t.dm.refresh(&document).unwrap();
    assert_eq!(Value::from("before"), get(&document, "prop1"));
    assert!(!has_changes());
}

/// `EmbeddableDocumentFactoryTest`, `GenericDocumentRepositoryDecoratorTest`.
#[test]
fn embedded_documents_are_saved_and_searched() {
    require_server!();
    let t = setup("foundry_embeddable");
    let document = new_object(WITH_EMBEDDABLE);
    set(&document, "embeddable", new_embeddable("one"));
    set(&document, "embeddables", array_collection([]));
    append(&document, "embeddables", new_embeddable("two"));
    append(&document, "embeddables", new_embeddable("three"));

    let found = reload(&t, &document);
    let prop1 = |value: &Value| get(object(value), "prop1");
    assert_eq!(Value::from("one"), prop1(&get(&found, "embeddable")));
    let embeddables = get(&found, "embeddables");
    assert_eq!(2, count(&embeddables));
    assert_eq!(Value::from("two"), prop1(&index(&embeddables, 0)));
    assert_eq!(Value::from("three"), prop1(&index(&embeddables, 1)));

    let repository = t.dm.get_repository(WITH_EMBEDDABLE).unwrap();
    for criteria in [
        php_array! { "embeddable" => new_embeddable("one") },
        php_array! { "embeddable.prop1" => "one" },
    ] {
        let by = repository.find_one_by(&criteria, None).unwrap();
        assert_same(&found, &by.expect("the document"));
    }
    assert!(
        repository
            .find_one_by(
                &php_array! { "embeddable" => new_embeddable("other") },
                None
            )
            .unwrap()
            .is_none()
    );
}

#[test]
fn untyped_fields_take_the_type_of_their_property() {
    require_server!();
    let t = setup("foundry_readonly");
    let document = new_object(WITH_READONLY);
    set(&document, "prop", 5_i64);
    set(&document, "embedded", new_embeddable("embedded"));
    set(&document, "date", date().object());

    let found = reload(&t, &document);
    assert_eq!(Value::Int(5), get(&found, "prop"));
    assert_eq!(
        Value::from("embedded"),
        get(object(&get(&found, "embedded")), "prop1")
    );
    let date = get(&found, "date");
    assert_eq!("DateTimeImmutable", object(&date).class());
    assert_eq!(1_600_000_000, timestamp(&date));
}

#[test]
fn binary_uuids_are_identifiers() {
    require_server!();
    let t = setup("foundry_uid");
    let bytes: Vec<u8> = (0x80..0x90).collect();
    let document = new_object(WITH_UID);
    set(&document, "id", PhpString::from(bytes.clone()));

    let found = reload(&t, &document);
    let id = get(&found, "id").to_php_string().unwrap();
    assert_eq!(bytes, id.as_bytes());
}

#[test]
fn arrays_of_enums_are_saved() {
    require_server!();
    let t = setup("foundry_enum_arrays");
    let document = new_object(WITH_ENUM_ARRAYS);
    let strings = Value::Array(PhpArray::list([
        enum_case(STRING_ENUM, 1),
        enum_case(STRING_ENUM, 0),
    ]));
    let ints = Value::Array(php_array! { "first" => enum_case(INT_ENUM, 0) });
    set(&document, "stringEnums", strings.clone());
    set(&document, "intEnums", ints.clone());

    let found = reload(&t, &document);
    assert!(strings.identical(&get(&found, "stringEnums")));
    assert!(ints.identical(&get(&found, "intEnums")));
}

#[test]
fn relations_are_persisted_and_searched() {
    require_server!();
    let t = setup("foundry_relation");
    let listened = new_object(FOR_EVENTS);
    set(&listened, "name", "listened");
    let document = new_object(WITH_RELATION);
    set(&document, "name", "document");
    set(&document, "listened", Value::Object(listened.clone()));

    let found = reload(&t, &document);
    let relation = get(&found, "listened");
    assert_eq!(get(&listened, "id"), get(object(&relation), "id"));
    assert_eq!(Value::from("listened"), get(object(&relation), "name"));
    let by =
        t.dm.get_repository(WITH_RELATION)
            .unwrap()
            .find_one_by(&php_array! { "listened" => relation }, None)
            .unwrap();
    assert_same(&found, &by.expect("the document"));
}

/// The stored data of a document, as Foundry's users read it in Mongo.
#[test]
fn the_stored_document_has_database_values() {
    require_server!();
    let t = setup("foundry_stored");
    let document = new_generic("stored");
    set(&document, "stringEnum", enum_case(STRING_ENUM, 1));
    save(&t, &document);
    let raw =
        t.dm.get_document_collection(GENERIC_DOCUMENT)
            .unwrap()
            .find_one(
                &Value::Array(php_array! { "_id" => 1_i64 }),
                &PhpArray::new(),
            )
            .unwrap();
    assert!(loose_equals(&Value::from("W"), &at(&raw, "stringEnum")));
    assert!(at(&raw, "intEnum").is_null());
    assert_eq!(Value::Int(0), at(&raw, "propInteger"));
}

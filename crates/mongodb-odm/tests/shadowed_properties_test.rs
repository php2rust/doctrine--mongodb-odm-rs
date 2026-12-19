//! A class and its parent that both declare a private property of the same
//! name have a value each, against what PHP 8.4.27 does
//! (`oracle/recorders/shadowed_properties.php`): the `(array)` cast,
//! reflection, lazy ghosts, hydration, the clone of an embedded document
//! (and its `__clone()`) and change detection.
//!
//! Upstream: none

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, LazyLock, Once};

use php_value::{Object, PhpArray, Thrown, Value, json, php_array};
use php2rust_doctrine_mongodb_odm::mapping::attributes::{
    AbstractField, ClassAttributes, Document, EmbedOne, EmbeddedDocument, Field, Id,
    MappedSuperclass, register_attributes,
};
use php2rust_doctrine_mongodb_odm::object::{DocumentObject, register_method, void_method};
use php2rust_doctrine_persistence::mapping::ClassMetadata as _;
use php2rust_doctrine_persistence::php_reflection::{
    self, ClassInfo, PropertyInfo, ReflectionProperty,
};

use crate::require_server;
use crate::support::{TestCase, declare_class_info, new_object, object};

const BASE: &str = "Shadow\\Base";
const CHILD: &str = "Shadow\\Child";
const ID_CHILD: &str = "Shadow\\IdChild";
const PLAIN_BASE: &str = "Shadow\\PlainBase";
const MAPPED_CHILD: &str = "Shadow\\MappedChild";
const BOTH: &str = "Shadow\\Both";
const EMBEDDED: &str = "Shadow\\Embedded";
const OWNER: &str = "Shadow\\Owner";
const CLONED: &str = "Shadow\\Cloned";
const CLONE_OWNER: &str = "Shadow\\CloneOwner";
const READONLY_BASE: &str = "Shadow\\ReadonlyBase";
const READONLY_CHILD: &str = "Shadow\\ReadonlyChild";

/// `$value[$key]` of a recorded array.
#[track_caller]
fn at(value: &Value, key: &str) -> Value {
    match value {
        Value::Array(array) => array.get(&key.into()).cloned().expect(key),
        other => panic!("{key} of {other:?}"),
    }
}

/// What PHP gives under `key`.
#[track_caller]
fn recorded(key: &str) -> Value {
    static RECORDED: LazyLock<Value> = LazyLock::new(|| {
        json::decode_assoc(include_bytes!("data/shadowed_properties.json"), 512, false)
            .expect("JSON")
    });
    at(&RECORDED, key)
}

fn field(r#type: &str, name: &str) -> Field {
    Field {
        field: AbstractField {
            r#type: Some(r#type.to_owned()),
            name: Some(name.to_owned()),
            ..AbstractField::default()
        },
        ..Field::default()
    }
}

fn document(class: &str, collection: &str) -> ClassAttributes {
    ClassAttributes::new(class).class(Document::collection(collection))
}

fn id(attributes: ClassAttributes) -> ClassAttributes {
    let mut id = Id::strategy("NONE");
    id.field.r#type = Some("int".to_owned());
    attributes.property("id", [id.into()])
}

/// `?string $secret = '$default'`.
fn secret(default: &str) -> PropertyInfo {
    PropertyInfo::typed("secret", "string", true).default_value(default.into())
}

fn null(name: &str, r#type: &str) -> PropertyInfo {
    PropertyInfo::typed(name, r#type, true).default_value(Value::Null)
}

/// `private int $code;`
fn code() -> PropertyInfo {
    PropertyInfo::typed("code", "int", false)
        .no_default()
        .private()
}

fn declare_mapped_classes() {
    declare_class_info(
        ClassInfo::class(BASE)
            .property(null("id", "int").private())
            .property(secret("base default").private())
            .property(code()),
    );
    register_attributes(
        id(ClassAttributes::new(BASE).class(MappedSuperclass::default()))
            .property("secret", [field("string", "base_secret").into()])
            .property("code", [Field::typed("int").into()]),
    );
    declare_class_info(
        ClassInfo::class(CHILD)
            .extends(BASE)
            .property(secret("child default").private())
            .property(code())
            .property(null("name", "string")),
    );
    register_attributes(document(CHILD, "child").property("name", [Field::typed("string").into()]));
    declare_class_info(
        ClassInfo::class(ID_CHILD).extends(BASE).property(
            PropertyInfo::typed("id", "int", true)
                .default_value(Value::Int(7))
                .private(),
        ),
    );
    register_attributes(document(ID_CHILD, "id_child"));
    declare_class_info(
        ClassInfo::class(BOTH)
            .extends(BASE)
            .property(secret("child default").private()),
    );
    register_attributes(
        document(BOTH, "both").property("secret", [field("string", "child_secret").into()]),
    );

    declare_class_info(
        ClassInfo::class(MAPPED_CHILD)
            .extends(PLAIN_BASE)
            .property(null("id", "int"))
            .property(secret("child default").private()),
    );
    register_attributes(
        id(document(MAPPED_CHILD, "mapped_child"))
            .property("secret", [Field::typed("string").into()]),
    );
    declare_class_info(
        ClassInfo::class(EMBEDDED)
            .extends(PLAIN_BASE)
            .property(secret("child default").private()),
    );
    register_attributes(
        ClassAttributes::new(EMBEDDED)
            .class(EmbeddedDocument)
            .property("secret", [Field::typed("string").into()]),
    );
    declare_class_info(
        ClassInfo::class(OWNER)
            .property(null("id", "int"))
            .property(null("embedded", EMBEDDED)),
    );
    register_attributes(
        id(document(OWNER, "owner")).property("embedded", [EmbedOne::target(EMBEDDED).into()]),
    );
}

/// `Cloned::$clones`.
static CLONES: AtomicI64 = AtomicI64::new(0);

fn declare_cloned() {
    declare_class_info(ClassInfo::class(CLONED).property(null("name", "string")));
    register_attributes(
        ClassAttributes::new(CLONED)
            .class(EmbeddedDocument)
            .property("name", [Field::typed("string").into()]),
    );
    register_method(
        CLONED,
        "__clone",
        void_method(|this, _| {
            CLONES.fetch_add(1, Ordering::Relaxed);
            let Value::String(name) = get(this, CLONED, "name") else {
                panic!("a name");
            };
            let name = format!("{} cloned", name.to_string_lossy());
            set(this, CLONED, "name", name);
            Ok(())
        }),
    );
    declare_class_info(
        ClassInfo::class(CLONE_OWNER)
            .property(null("id", "int"))
            .property(null("embedded", CLONED)),
    );
    register_attributes(
        id(document(CLONE_OWNER, "clone_owner"))
            .property("embedded", [EmbedOne::target(CLONED).into()]),
    );
}

fn declare_classes() {
    declare_class_info(ClassInfo::class(PLAIN_BASE).property(secret("base default").private()));
    declare_mapped_classes();
    declare_cloned();
    declare_class_info(
        ClassInfo::class("Shadow\\Middle")
            .extends(PLAIN_BASE)
            .property(secret("middle default").private()),
    );
    declare_class_info(ClassInfo::class("Shadow\\Leaf").extends("Shadow\\Middle"));
    declare_class_info(
        ClassInfo::class("Shadow\\PublicChild")
            .extends(PLAIN_BASE)
            .property(secret("child default")),
    );
    let prop = || {
        PropertyInfo::typed("prop", "int", false)
            .readonly()
            .no_default()
            .private()
    };
    declare_class_info(ClassInfo::class(READONLY_BASE).property(prop()));
    declare_class_info(
        ClassInfo::class(READONLY_CHILD)
            .extends(READONLY_BASE)
            .property(prop()),
    );
}

fn declare() {
    static ONCE: Once = Once::new();
    ONCE.call_once(declare_classes);
}

fn ghost(object: &Object) -> &DocumentObject {
    object.downcast_ref().expect("a document")
}

fn lazy(object: &Object) -> bool {
    ghost(object).is_uninitialized_lazy_object()
}

fn property(class: &str, name: &str) -> ReflectionProperty {
    ReflectionProperty::new(class, name).expect("a property")
}

#[track_caller]
fn get(object: &Object, class: &str, name: &str) -> Value {
    property(class, name).get_value(&**object).expect("a value")
}

#[track_caller]
fn set(object: &Object, class: &str, name: &str, value: impl Into<Value>) {
    property(class, name)
        .set_value(&**object, value.into())
        .expect("a write");
}

/// The key of `(array) $object` for the port's property name: the port
/// gives a private property its plain name unless a child class declares
/// it again.
fn cast_key(class: &str, name: &str) -> String {
    let mut current = php_reflection::class_info(class);
    while let Some(info) = current {
        if info.properties().iter().any(|known| known.name() == name) {
            return if property(info.name(), name).is_private() {
                format!("\0{}\0{name}", info.name())
            } else {
                name.to_owned()
            };
        }
        current = info.parent().and_then(php_reflection::class_info);
    }
    // PHP's key already.
    name.to_owned()
}

/// `(array) $object`, whatever the order.
fn raw(object: &Object) -> BTreeMap<String, Value> {
    object
        .properties()
        .iter()
        .map(|(key, value)| {
            let name = String::from_utf8(key.bytes().to_vec()).unwrap();
            (cast_key(object.class(), &name), value.clone())
        })
        .collect()
}

/// A recorded `(array)` cast, whatever the order.
#[track_caller]
fn cast(recorded: &Value) -> BTreeMap<String, Value> {
    let Value::Array(array) = recorded else {
        panic!("{recorded:?} is no cast")
    };
    array
        .iter()
        .map(|(key, value)| {
            (
                String::from_utf8(key.bytes().to_vec()).unwrap(),
                value.clone(),
            )
        })
        .collect()
}

/// `['class' => $e::class, 'message' => $e->getMessage()]` of an error,
/// else the value.
fn attempt(result: Result<impl Into<Value>, Thrown>) -> Value {
    match result {
        Ok(value) => value.into(),
        Err(error) => Value::Array(php_array! {
            "class" => error.class,
            "message" => Value::String(error.message),
        }),
    }
}

#[test]
fn a_new_object_has_both_values() {
    declare();
    for class in [
        "Child",
        "MappedChild",
        "Middle",
        "Leaf",
        "PublicChild",
        "ReadonlyChild",
    ] {
        let object = new_object(&format!("Shadow\\{class}"));
        assert_eq!(cast(&at(&recorded("new"), class)), raw(&object), "{class}");
    }
    for class in ["Child", "Leaf", "PublicChild"] {
        let declaring = ReflectionProperty::new(&format!("Shadow\\{class}"), "secret")
            .map(|property| property.class().to_owned());
        assert_eq!(
            at(&recorded("declaring"), class),
            attempt(declaring),
            "{class}"
        );
    }
}

#[test]
fn reflection_uses_the_declaring_class() {
    declare();
    let child = new_object(CHILD);
    set(&child, BASE, "secret", "base");
    assert_eq!(cast(&recorded("set_base")), raw(&child));
    set(&child, CHILD, "secret", "child");
    assert_eq!(cast(&recorded("set_child")), raw(&child));
    let values = php_array! {
        "base" => get(&child, BASE, "secret"), "child" => get(&child, CHILD, "secret"),
    };
    assert_eq!(recorded("get"), Value::Array(values));

    set(&child, BASE, "code", 1_i64);
    let typed = recorded("typed");
    for (class, key) in [(BASE, "base"), (CHILD, "child")] {
        let code = property(class, "code");
        assert_eq!(
            at(&typed, key),
            Value::from(code.is_initialized(&*child)),
            "{key}"
        );
        assert_eq!(
            at(&typed, &format!("{key}_value")),
            attempt(code.get_value(&*child)),
            "{key}"
        );
    }
    assert_eq!(cast(&at(&typed, "raw")), raw(&child));

    property(BASE, "secret").unset_value(&*child).unwrap();
    assert_eq!(cast(&recorded("unset_base")), raw(&child));
}

#[test]
fn each_readonly_property_is_written_once() {
    declare();
    let object = new_object(READONLY_CHILD);
    let write = |class: &str, value: i64| {
        let written = property(class, "prop").set_value(&*object, value.into());
        attempt(written.map(|()| Value::Null))
    };
    assert_eq!(Value::Null, write(READONLY_BASE, 1));
    let expected = recorded("readonly");
    assert_eq!(cast(&at(&expected, "raw")), raw(&object));
    assert_eq!(at(&expected, "child"), write(READONLY_CHILD, 2));
    assert_eq!(at(&expected, "base_again"), write(READONLY_BASE, 3));
    assert_eq!(at(&expected, "child_again"), write(READONLY_CHILD, 4));
    assert_eq!(cast(&at(&expected, "raw_after")), raw(&object));
}

fn reset() -> Object {
    declare();
    let object = new_object(CHILD);
    ghost(&object)
        .reset_as_lazy_ghost(|child| {
            property(BASE, "secret").set_value(&**child, "loaded base".into())
        })
        .unwrap();
    object
}

#[test]
fn each_property_of_a_ghost_is_lazy() {
    let object = reset();
    let check = |key: &str| {
        let expected = recorded(key);
        assert_eq!(at(&expected, "lazy"), Value::from(lazy(&object)), "{key}");
        assert_eq!(cast(&at(&expected, "raw")), raw(&object), "{key}");
    };
    check("ghost");
    assert!(ghost(&object).set("secret", "raw child".into()));
    check("ghost_raw_child");
    let child = php_array! {
        "value" => get(&object, CHILD, "secret"), "lazy" => lazy(&object),
    };
    assert_eq!(recorded("ghost_read_child"), Value::Array(child));
    let base = get(&object, BASE, "secret");
    assert_eq!(at(&recorded("ghost_read_base"), "value"), base);
    check("ghost_read_base");

    let object = reset();
    ghost(&object).mark_lazy_object_as_initialized();
    assert_eq!(cast(&recorded("ghost_marked")), raw(&object));
}

fn set_up(test: &str) -> TestCase {
    declare();
    let classes = [
        CHILD,
        ID_CHILD,
        MAPPED_CHILD,
        EMBEDDED,
        OWNER,
        CLONED,
        CLONE_OWNER,
    ];
    TestCase::new(test, &classes)
}

fn rows(t: &TestCase, class: &str) -> Value {
    let collection = t.dm.get_document_collection(class).unwrap();
    let rows = collection
        .find(&Value::Array(PhpArray::new()), &PhpArray::new())
        .unwrap()
        .to_array()
        .unwrap();
    Value::Array(PhpArray::list(rows))
}

fn changes(t: &TestCase, document: &Object) -> Value {
    let uow = t.dm.get_unit_of_work();
    uow.compute_change_sets().unwrap();
    Value::Array(uow.get_document_change_set(document))
}

fn find(t: &TestCase, class: &str) -> Object {
    t.dm.find(class, &Value::Int(1))
        .unwrap()
        .expect("a document")
}

/// The ODM lets a class map the property its parent maps too; the class's
/// mapping replaces the parent's.
#[test]
fn the_mapping_of_the_child_replaces_the_one_of_the_parent() {
    declare();
    let t = TestCase::new("shadowed_properties_fields", &[CHILD, MAPPED_CHILD, BOTH]);
    for class in ["Child", "MappedChild", "Both"] {
        let metadata =
            t.dm.get_class_metadata(&format!("Shadow\\{class}"))
                .unwrap();
        let names = metadata.get_field_names().into_iter().map(|field| {
            let mapping = metadata.get_field_mapping(&field).unwrap();
            mapping.get(&"name".into()).cloned().expect("a name")
        });
        assert_eq!(
            at(&recorded("fields"), class),
            Value::Array(PhpArray::list(names)),
            "{class}"
        );
    }
}

#[test]
fn the_mapped_property_of_the_parent_is_hydrated_and_saved() {
    require_server!();
    let t = set_up("shadowed_properties_parent");
    let child = new_object(CHILD);
    set(&child, BASE, "id", 1_i64);
    set(&child, BASE, "code", 10_i64);
    set(&child, CHILD, "code", 20_i64);
    set(&child, BASE, "secret", "base");
    set(&child, CHILD, "secret", "child");
    t.dm.persist(&child).unwrap();
    t.dm.flush().unwrap();
    assert_eq!(recorded("child_stored"), rows(&t, CHILD));

    set(&child, CHILD, "secret", "child changed");
    assert_eq!(recorded("child_change"), changes(&t, &child));
    set(&child, BASE, "secret", "base changed");
    assert_eq!(recorded("base_change"), changes(&t, &child));
    t.dm.flush().unwrap();
    assert_eq!(recorded("base_stored"), rows(&t, CHILD));

    t.dm.clear().unwrap();
    let found = find(&t, CHILD);
    assert_eq!(cast(&recorded("child_found")), raw(&found));
    let class = t.dm.get_class_metadata(CHILD).unwrap();
    let field = recorded("child_field");
    let value = class.get_field_value(&found, "secret").unwrap();
    assert_eq!(at(&field, "get"), value);
    class
        .set_field_value(&found, "secret", "field".into())
        .unwrap();
    assert_eq!(cast(&at(&field, "set")), raw(&found));
    t.dm.refresh(&found).unwrap();
    assert_eq!(cast(&recorded("child_refreshed")), raw(&found));
}

#[test]
fn a_reference_loads_the_property_of_the_parent() {
    require_server!();
    let t = set_up("shadowed_properties_reference");
    let child = new_object(CHILD);
    set(&child, BASE, "id", 1_i64);
    set(&child, BASE, "code", 10_i64);
    set(&child, BASE, "secret", "base changed");
    t.dm.persist(&child).unwrap();
    t.dm.flush().unwrap();
    t.dm.clear().unwrap();

    let reference = t.dm.get_reference(CHILD, &Value::Int(1)).unwrap();
    let expected = recorded("reference");
    assert_eq!(at(&expected, "lazy"), Value::from(lazy(&reference)));
    assert_eq!(cast(&at(&expected, "raw")), raw(&reference));
    let expected = recorded("reference_read");
    assert_eq!(at(&expected, "child"), get(&reference, CHILD, "secret"));
    assert_eq!(at(&expected, "base"), get(&reference, BASE, "secret"));
    assert_eq!(at(&expected, "lazy"), Value::from(lazy(&reference)));
    assert_eq!(cast(&at(&expected, "raw")), raw(&reference));
}

#[test]
fn a_reference_gets_the_identifier_of_the_parent() {
    let t = set_up("shadowed_properties_identifier");
    let reference = t.dm.get_reference(ID_CHILD, &Value::Int(1)).unwrap();
    let expected = recorded("id_reference");
    assert_eq!(at(&expected, "lazy"), Value::from(lazy(&reference)));
    assert_eq!(cast(&at(&expected, "raw")), raw(&reference));
}

#[test]
fn the_mapped_property_of_the_child_is_hydrated_and_saved() {
    require_server!();
    let t = set_up("shadowed_properties_child");
    let mapped = new_object(MAPPED_CHILD);
    set(&mapped, MAPPED_CHILD, "id", 1_i64);
    set(&mapped, PLAIN_BASE, "secret", "base");
    set(&mapped, MAPPED_CHILD, "secret", "child");
    t.dm.persist(&mapped).unwrap();
    t.dm.flush().unwrap();
    assert_eq!(recorded("mapped_stored"), rows(&t, MAPPED_CHILD));

    set(&mapped, PLAIN_BASE, "secret", "base changed");
    assert_eq!(recorded("mapped_base_change"), changes(&t, &mapped));
    set(&mapped, MAPPED_CHILD, "secret", "child changed");
    assert_eq!(recorded("mapped_child_change"), changes(&t, &mapped));
    t.dm.flush().unwrap();
    t.dm.clear().unwrap();
    let found = find(&t, MAPPED_CHILD);
    assert_eq!(cast(&recorded("mapped_found")), raw(&found));
}

/// Two saved owners of `embedded`.
fn save_owners(t: &TestCase, class: &str, embedded: &Object) -> [Object; 2] {
    let owners = [1_i64, 2].map(|id| {
        let owner = new_object(class);
        set(&owner, class, "id", id);
        set(&owner, class, "embedded", Value::Object(embedded.clone()));
        t.dm.persist(&owner).unwrap();
        owner
    });
    t.dm.flush().unwrap();
    owners
}

/// The second owner of an embedded document gets a clone, with both values.
#[test]
fn the_clone_of_an_embedded_document_has_both_values() {
    require_server!();
    let t = set_up("shadowed_properties_embedded");
    let embedded = new_object(EMBEDDED);
    set(&embedded, PLAIN_BASE, "secret", "base");
    set(&embedded, EMBEDDED, "secret", "child");
    let owners = save_owners(&t, OWNER, &embedded);
    let Value::Array(expected) = recorded("embedded") else {
        panic!("a list is recorded");
    };
    assert_eq!(expected.len(), owners.len());
    for (expected, owner) in expected.values().zip(&owners) {
        let of_owner = get(owner, OWNER, "embedded");
        let same = Arc::ptr_eq(&embedded, object(&of_owner));
        assert_eq!(at(expected, "same"), Value::from(same));
        assert_eq!(cast(&at(expected, "raw")), raw(object(&of_owner)));
    }
}

#[test]
fn cloning_an_embedded_document_calls_its_clone_method() {
    require_server!();
    let t = set_up("shadowed_properties_clone");
    let embedded = new_object(CLONED);
    set(&embedded, CLONED, "name", "name");
    let owners = save_owners(&t, CLONE_OWNER, &embedded);
    let names = owners.iter().map(|owner| {
        let of_owner = get(owner, CLONE_OWNER, "embedded");
        get(object(&of_owner), CLONED, "name")
    });
    let expected = recorded("embedded_clone");
    assert_eq!(at(&expected, "names"), Value::Array(PhpArray::list(names)));
    assert_eq!(
        at(&expected, "clones"),
        Value::Int(CLONES.load(Ordering::Relaxed))
    );
    assert_eq!(at(&expected, "stored"), rows(&t, CLONE_OWNER));
}

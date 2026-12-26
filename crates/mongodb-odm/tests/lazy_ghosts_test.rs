//! Lazy ghosts, against what PHP 8.4.27 does
//! (`oracle/recorders/lazy_ghosts.php`): the object alone, and a document
//! the document manager knows, reset as zenstruck/foundry's
//! `PersistedObjectsTracker` resets it.
//!
//! Upstream: none

use std::any::Any;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, Once};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, json, php_array};
use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError};
use php2rs_doctrine_mongodb_odm::event::{
    DocumentNotFoundEventArgs, LifecycleEventArgs, PreLoadEventArgs, PreUpdateEventArgs,
};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, ReferenceMany, ReferenceOne, register_attributes,
};
use php2rs_doctrine_mongodb_odm::mapping::class_metadata::ClassMetadata;
use php2rs_doctrine_mongodb_odm::object::DocumentObject;
use php2rs_doctrine_mongodb_odm::{DocumentManager, UnitOfWork};
use php2rs_doctrine_persistence::mapping::ClassMetadata as _;
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo, ReflectionProperty};

use crate::require_server;
use crate::support::{TestCase, at, declare_class_info, get, new_object, object};

const DOC: &str = "Lazy\\Doc";
const READONLY_DOC: &str = "Lazy\\ReadonlyDoc";
const FINAL_READONLY_DOC: &str = "Lazy\\FinalReadonlyDoc";
const DOC_PROPERTIES: [&str; 6] = ["id", "name", "count", "ref", "many", "unmapped"];

/// What PHP gives under `key`.
fn recorded(key: &str) -> Value {
    static RECORDED: LazyLock<Value> = LazyLock::new(|| {
        json::decode_assoc(include_bytes!("data/lazy_ghosts.json"), 512, false).expect("JSON")
    });
    let value = at(&RECORDED, key);
    assert!(!value.is_null(), "{key} is not recorded");
    value
}

#[track_caller]
fn assert_recorded(key: &str, actual: PhpArray) {
    assert_eq!(recorded(key), Value::Array(actual), "{key}");
}

fn declare_documents() {
    let null =
        |name: &str, ty: &str| PropertyInfo::typed(name, ty, true).default_value(Value::Null);
    let id = || {
        let mut id = Id::strategy("NONE");
        id.field.r#type = Some("int".to_owned());
        id
    };
    let mut reference = ReferenceOne::target(DOC);
    reference.0.cascade = Value::Array(PhpArray::list([Value::from("persist")]));
    declare_class_info(
        ClassInfo::class(DOC)
            .property(null("id", "int"))
            .property(null("name", "string"))
            .property(PropertyInfo::typed("count", "int", false).default_value(Value::Int(5)))
            .property(null("ref", DOC))
            .property(PropertyInfo::new("many").default_value(Value::Array(PhpArray::new())))
            .property(
                PropertyInfo::typed("unmapped", "string", false)
                    .default_value(Value::from("default")),
            ),
    );
    register_attributes(
        ClassAttributes::new(DOC)
            .class(Document::default())
            .property("id", [id().into()])
            .property("name", [Field::typed("string").into()])
            .property("count", [Field::typed("int").into()])
            .property("ref", [reference.into()])
            .property("many", [ReferenceMany::target(DOC).into()]),
    );
    for class in [
        ClassInfo::class(READONLY_DOC),
        ClassInfo::class(FINAL_READONLY_DOC).final_class(),
    ] {
        let name = class.name().to_owned();
        declare_class_info(
            class
                .property(PropertyInfo::typed("id", "int", true).default_value(Value::Null))
                .property(
                    PropertyInfo::typed("prop", "int", false)
                        .readonly()
                        .no_default(),
                ),
        );
        register_attributes(
            ClassAttributes::new(&name)
                .class(Document::default())
                .property("id", [id().into()])
                .property("prop", [Field::typed("int").into()]),
        );
    }
}

fn declare() {
    static ONCE: Once = Once::new();
    ONCE.call_once(declare_documents);
}

fn ghost(object: &Object) -> &DocumentObject {
    DocumentObject::of(&**object).expect("a document")
}

fn lazy(object: &Object) -> bool {
    ghost(object).is_uninitialized_lazy_object()
}

/// `(array) $object`, an object as its class name.
fn raw(object: &Object) -> PhpArray {
    let mut values = PhpArray::new();
    for (key, value) in object.properties().iter() {
        let value = match value {
            Value::Object(object) => Value::from(object.class()),
            other => other.clone(),
        };
        values.insert(key.clone(), value);
    }
    values
}

/// `$object->$name`.
fn read(object: &Object, name: &str) -> Value {
    ghost(object)
        .read(name)
        .expect("a loaded document")
        .unwrap_or_default()
}

/// `$object->$name = $value`.
fn assign(object: &Object, name: &str, value: impl Into<Value>) {
    assert!(ghost(object).assign(name, value.into()).expect("a write"));
}

fn doc(id: i64, name: &str) -> Object {
    declare();
    let doc = new_object(DOC);
    assign(&doc, "id", id);
    assign(&doc, "name", name);
    assign(&doc, "unmapped", "changed");
    doc
}

/// `['class' => $e::class, 'message' => $e->getMessage()]` of an error, else
/// the value.
fn attempt(result: Result<impl Into<Value>, Thrown>) -> Value {
    match result {
        Ok(value) => value.into(),
        Err(error) => Value::Array(php_array! {
            "class" => error.class,
            "message" => Value::String(error.message),
        }),
    }
}

/// `$object->$name`, or its error.
fn attempt_read(object: &Object, name: &str) -> Value {
    attempt(ghost(object).read(name).map(Option::unwrap_or_default))
}

#[derive(Clone, Default)]
struct Calls(Arc<AtomicI64>);

impl Calls {
    fn add(&self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }

    fn get(&self) -> i64 {
        self.0.load(Ordering::Relaxed)
    }

    /// The recorder's `$initializer`.
    fn initializer(&self) -> impl Fn(&Object) -> Result<(), Thrown> + Send + Sync + use<> {
        let calls = self.clone();
        move |doc| {
            calls.add();
            assign(doc, "id", 9_i64);
            assign(doc, "name", "loaded");
            Ok(())
        }
    }
}

/// A document that became a ghost, and the calls of its initializer.
fn reset() -> (Object, Calls) {
    let calls = Calls::default();
    let doc = doc(1, "one");
    ghost(&doc)
        .reset_as_lazy_ghost(calls.initializer())
        .unwrap();
    (doc, calls)
}

fn property(name: &str) -> ReflectionProperty {
    ReflectionProperty::new(DOC, name).expect("a property")
}

#[test]
fn a_new_ghost_is_loaded_by_its_first_read() {
    declare();
    let calls = Calls::default();
    let doc = DocumentObject::new_lazy_ghost(DOC, calls.initializer()).expect("a ghost");
    assert_recorded(
        "new",
        php_array! { "lazy" => lazy(&doc), "raw" => raw(&doc), "calls" => calls.get() },
    );
    let name = read(&doc, "name");
    assert_recorded(
        "new_read",
        php_array! {
            "name" => name, "lazy" => lazy(&doc), "calls" => calls.get(), "raw" => raw(&doc),
        },
    );
    assert!(DocumentObject::new_lazy_ghost("Lazy\\Missing", |_| Ok(())).is_none());
}

#[test]
fn an_object_becomes_a_ghost() {
    let (doc, calls) = reset();
    assert_recorded(
        "reset",
        php_array! { "lazy" => lazy(&doc), "raw" => raw(&doc), "calls" => calls.get() },
    );
    let again = ghost(&doc).reset_as_lazy_ghost(calls.initializer());
    assert_eq!(recorded("reset_again"), attempt(again.map(|()| "done")));
    assign(&doc, "count", 7_i64);
    assert_recorded(
        "reset_write",
        php_array! {
            "count" => 7_i64, "lazy" => lazy(&doc), "calls" => calls.get(), "raw" => raw(&doc),
        },
    );
}

#[test]
fn every_access_to_a_lazy_property_loads_the_object() {
    let (doc, calls) = reset();
    let isset = doc.property(b"ref").is_some_and(|value| !value.is_null());
    assert_recorded(
        "isset",
        php_array! { "isset" => isset, "lazy" => lazy(&doc), "calls" => calls.get() },
    );

    let (doc, calls) = reset();
    let initialized = property("count").is_initialized(&*doc);
    assert_recorded(
        "is_initialized",
        php_array! {
            "initialized" => initialized, "lazy" => lazy(&doc), "calls" => calls.get(),
        },
    );

    let (doc, calls) = reset();
    let value = property("count").get_value(&*doc).unwrap();
    assert_recorded(
        "get_raw_value",
        php_array! { "value" => value, "lazy" => lazy(&doc), "calls" => calls.get() },
    );

    let (doc, calls) = reset();
    property("name").set_value(&*doc, "set".into()).unwrap();
    assert_recorded(
        "set_value",
        php_array! {
            "name" => read(&doc, "name"), "lazy" => lazy(&doc), "calls" => calls.get(),
        },
    );

    let (doc, calls) = reset();
    property("count").unset_value(&*doc).unwrap();
    assert_recorded(
        "unset",
        php_array! { "lazy" => lazy(&doc), "calls" => calls.get(), "raw" => raw(&doc) },
    );
}

#[test]
fn skipped_properties_do_not_load_the_object() {
    let (doc, calls) = reset();
    assert!(ghost(&doc).set("id", Value::Int(3)));
    ghost(&doc).skip_lazy_property("unmapped");
    assert_recorded(
        "skipped",
        php_array! {
            "id" => read(&doc, "id"), "unmapped" => read(&doc, "unmapped"), "lazy" => lazy(&doc),
            "calls" => calls.get(), "raw" => raw(&doc),
        },
    );
    assign(&doc, "id", 4_i64);
    assert_recorded(
        "skipped_write",
        php_array! { "lazy" => lazy(&doc), "calls" => calls.get(), "id" => read(&doc, "id") },
    );
    read(&doc, "name");
    assert_recorded(
        "skipped_loaded",
        php_array! { "lazy" => lazy(&doc), "calls" => calls.get(), "raw" => raw(&doc) },
    );

    let (doc, calls) = reset();
    for name in DOC_PROPERTIES {
        ghost(&doc).skip_lazy_property(name);
    }
    assert_recorded(
        "all_skipped",
        php_array! { "lazy" => lazy(&doc), "calls" => calls.get(), "raw" => raw(&doc) },
    );

    let (doc, calls) = reset();
    ghost(&doc).mark_lazy_object_as_initialized();
    assert_recorded(
        "marked",
        php_array! { "lazy" => lazy(&doc), "calls" => calls.get(), "raw" => raw(&doc) },
    );
}

#[test]
fn the_initializer_runs_once() {
    let (doc, calls) = reset();
    ghost(&doc).initialize().unwrap();
    ghost(&doc).initialize().unwrap();
    assert_recorded(
        "initialized",
        php_array! {
            "same" => true, "lazy" => lazy(&doc), "calls" => calls.get(), "raw" => raw(&doc),
        },
    );
}

#[test]
fn a_failed_initializer_leaves_the_ghost_as_it_was() {
    let failing = |calls: &Calls, partial: bool| {
        let calls = calls.clone();
        move |doc: &Object| {
            calls.add();
            if partial {
                assign(doc, "count", 6_i64);
                assign(doc, "name", "partial");
            }
            Err(Thrown::new("RuntimeException", "failed", 0))
        }
    };

    let calls = Calls::default();
    let document = doc(1, "one");
    ghost(&document)
        .reset_as_lazy_ghost(failing(&calls, true))
        .unwrap();
    let mut actual = php_array! {
        "error" => attempt_read(&document, "name"), "lazy" => lazy(&document),
        "calls" => calls.get(), "raw" => raw(&document),
    };
    actual.insert("again", attempt_read(&document, "name"));

    actual.insert("calls_again", Value::from(calls.get()));
    assert_recorded("failed", actual);

    let calls = Calls::default();
    let document = doc(1, "one");
    ghost(&document)
        .reset_as_lazy_ghost(failing(&calls, false))
        .unwrap();
    ghost(&document).set("id", Value::Int(3));
    attempt_read(&document, "name");
    assert_recorded(
        "failed_skipped",
        php_array! {
            "lazy" => lazy(&document), "raw" => raw(&document), "id" => read(&document, "id"),
            "calls" => calls.get(),
        },
    );
}

#[test]
fn the_object_is_not_lazy_inside_its_initializer() {
    let inside = Arc::new(Mutex::new(PhpArray::new()));
    let document = doc(1, "one");
    let seen = Arc::clone(&inside);
    ghost(&document)
        .reset_as_lazy_ghost(move |doc| {
            let reset = ghost(doc).reset_as_lazy_ghost(|_| Ok(()));
            *seen.lock().unwrap() = php_array! {
                "lazy" => lazy(doc), "name" => read(doc, "name"), "count" => read(doc, "count"),
                "raw" => raw(doc), "reset" => attempt(reset.map(|()| "done")),
            };
            Ok(())
        })
        .unwrap();
    read(&document, "name");
    let inside = inside.lock().unwrap().clone();
    assert_recorded("inside", inside);
}

/// A final class keeps its readonly properties, which then cannot be
/// written again.
#[test]
fn readonly_properties_are_reset_unless_the_class_is_final() {
    declare();
    for class in [READONLY_DOC, FINAL_READONLY_DOC] {
        let document = new_object(class);
        assign(&document, "prop", 1_i64);
        assign(&document, "id", 1_i64);
        let calls = Calls::default();
        let counted = calls.clone();
        let result = ghost(&document).reset_as_lazy_ghost(move |doc| {
            counted.add();
            ghost(doc).assign("prop", Value::Int(2)).map(drop)
        });
        let mut actual = php_array! { "reset" => attempt(result.map(|()| "done")) };
        actual.insert("lazy", Value::from(lazy(&document)));
        actual.insert("raw", Value::from(raw(&document)));
        actual.insert("prop", attempt_read(&document, "prop"));

        actual.insert("calls", Value::from(calls.get()));
        actual.insert("id", attempt_read(&document, "id"));

        actual.insert("calls_after_id", Value::from(calls.get()));
        actual.insert("lazy_after", Value::from(lazy(&document)));
        actual.insert("raw_after", Value::from(raw(&document)));
        let short_name = class.trim_start_matches("Lazy\\");
        assert_eq!(
            at(&recorded("readonly"), short_name),
            Value::Array(actual),
            "{class}"
        );
    }
}

/// The recorder's listener: each event, and whether its document is lazy.
#[derive(Default)]
struct Listener(Mutex<Vec<String>>);

impl Listener {
    fn take(&self) -> PhpArray {
        PhpArray::list(self.0.lock().unwrap().drain(..).map(Value::from))
    }
}

impl EventListener for Listener {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        let args = event_args as &dyn Any;
        let document = args
            .downcast_ref::<LifecycleEventArgs>()
            .or_else(|| args.downcast_ref().map(PreLoadEventArgs::lifecycle))
            .or_else(|| args.downcast_ref().map(PreUpdateEventArgs::lifecycle))
            .or_else(|| {
                args.downcast_ref()
                    .map(DocumentNotFoundEventArgs::lifecycle)
            })
            .expect("lifecycle event arguments")
            .get_document();
        let state = if lazy(document) {
            "lazy"
        } else {
            "initialized"
        };
        self.0.lock().unwrap().push(format!("{event_name} {state}"));
        Ok(())
    }
}

/// `$args->disableException()`.
struct DisableException;

impl EventListener for DisableException {
    fn call(&self, _event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        (event_args as &dyn Any)
            .downcast_ref::<DocumentNotFoundEventArgs>()
            .expect("DocumentNotFoundEventArgs")
            .disable_exception(true);
        Ok(())
    }
}

/// What Foundry's `PersistedObjectsTracker` does, with its
/// `PersistenceManager::autorefresh()`.
fn track(dm: &Arc<DocumentManager>, object: &Object) {
    let id = read(object, "id");
    let snapshot = object.properties();
    let dm = Arc::clone(dm);
    ghost(object)
        .reset_as_lazy_ghost(move |object| autorefresh(&dm, object, &id, &snapshot))
        .unwrap();
}

fn autorefresh(
    dm: &Arc<DocumentManager>,
    object: &Object,
    id: &Value,
    snapshot: &PhpArray,
) -> Result<(), Thrown> {
    // `if ($this->getIdentifierValues($object))`: the array is never empty.
    if dm.refresh(object).is_ok() {
        return Ok(());
    }
    dm.detach(object)?;
    let values = dm
        .find(object.class(), id)?
        .map_or_else(|| snapshot.clone(), |found| found.properties());
    values.iter().try_for_each(|(name, value)| {
        let property = ReflectionProperty::new(object.class(), &property_name(name))?;
        if property.is_readonly() && property.is_initialized(&**object) {
            return Ok(());
        }
        property.set_value(&**object, value.clone())
    })
}

fn property_name(key: &Key) -> String {
    Value::from(key.clone())
        .to_php_string()
        .expect("a property name")
        .to_string_lossy()
        .into_owned()
}

struct Server {
    t: TestCase,
    listener: Arc<Listener>,
}

impl Server {
    fn new(test: &str) -> Self {
        declare();
        let t = TestCase::new(test, &[DOC, READONLY_DOC, FINAL_READONLY_DOC]);
        let listener = Arc::new(Listener::default());
        let events = t.dm.get_event_manager();
        let events_heard = [
            "preLoad",
            "postLoad",
            "preUpdate",
            "postUpdate",
            "preRemove",
            "postRemove",
            "documentNotFound",
        ];
        events.add_event_listener(
            &events_heard,
            Arc::clone(&listener) as Arc<dyn EventListener>,
        );
        Self { t, listener }
    }

    const fn dm(&self) -> &Arc<DocumentManager> {
        &self.t.dm
    }

    fn uow(&self) -> &UnitOfWork {
        self.t.dm.get_unit_of_work()
    }

    fn metadata(&self) -> Arc<ClassMetadata> {
        self.t.dm.get_class_metadata(DOC).unwrap()
    }

    fn contains(&self, document: &Object) -> bool {
        self.t.dm.contains(document)
    }

    /// `$dm->find(Doc::class, $id)`.
    fn find(&self, id: i64) -> Object {
        self.t
            .dm
            .find(DOC, &Value::Int(id))
            .unwrap()
            .expect("a document")
    }

    /// Two saved documents; the first one refers to the second when asked.
    fn fresh(&self, reference: bool) -> (Object, Object) {
        let dm = self.dm();
        dm.clear().unwrap();
        let collection = dm.get_document_collection(DOC).unwrap();
        collection
            .delete_many(&Value::Array(PhpArray::new()), &PhpArray::new())
            .unwrap();
        let one = doc(1, "one");
        let two = doc(2, "two");
        if reference {
            assign(&one, "ref", Value::Object(Arc::clone(&two)));
        }
        dm.persist(&two).unwrap();
        dm.persist(&one).unwrap();
        dm.flush().unwrap();
        self.listener.take();
        (one, two)
    }

    /// A saved document that became a ghost.
    fn tracked(&self) -> Object {
        let (one, _) = self.fresh(false);
        track(self.dm(), &one);
        one
    }

    fn update(&self, id: i64, set: PhpArray) {
        let collection = self.t.dm.get_document_collection(DOC).unwrap();
        collection
            .update_one(
                &Value::Array(php_array! { "_id" => id }),
                &Value::Array(php_array! { "$set" => set }),
                &PhpArray::new(),
            )
            .unwrap();
    }

    fn rename(&self, name: &str) {
        self.update(1, php_array! { "name" => name });
    }

    fn stored(&self) -> PhpArray {
        let collection = self.t.dm.get_document_collection(DOC).unwrap();
        let options = php_array! { "sort" => php_array! { "_id" => 1_i64 } };
        let cursor = collection
            .find(&Value::Array(PhpArray::new()), &options)
            .unwrap();
        PhpArray::list(cursor.to_array().unwrap().iter().map(|document| {
            Value::Array(php_array! {
                "_id" => at(document, "_id"), "name" => at(document, "name"),
                "count" => at(document, "count"),
            })
        }))
    }
}

#[test]
fn the_unit_of_work_does_not_load_a_managed_ghost() {
    require_server!();
    let s = Server::new("lazy_ghosts_managed");
    let one = s.tracked();
    let (dm, uow) = (s.dm(), s.uow());
    let mut actual = php_array! {
        "lazy" => lazy(&one),
        "uninitialized" => dm.is_uninitialized_object(&Value::Object(Arc::clone(&one))),
        "contains" => s.contains(&one),
        "in_identity_map" => uow.is_in_identity_map(&one).unwrap(),
        "state" => uow.get_document_state(&one, None).unwrap(),
        "identifier" => uow.get_document_identifier(&one),
        "identifier_value" => s.metadata().get_identifier_value(&one).unwrap(),
    };
    actual.insert("lazy_after", Value::from(lazy(&one)));
    actual.insert(
        "scheduled_for_insert",
        Value::from(uow.is_scheduled_for_insert(&one)),
    );
    assert_recorded("managed", actual);

    dm.persist(&one).unwrap();
    dm.flush().unwrap();
    assert_recorded(
        "managed_flush",
        php_array! { "lazy" => lazy(&one), "log" => s.listener.take(), "stored" => s.stored() },
    );

    s.rename("foo");
    let name = read(&one, "name");
    assert_recorded(
        "managed_read",
        php_array! {
            "name" => name, "lazy" => lazy(&one), "contains" => s.contains(&one),
            "raw" => raw(&one), "log" => s.listener.take(),
        },
    );

    assign(&one, "name", "bar");
    dm.flush().unwrap();
    assert_recorded(
        "managed_write",
        php_array! { "log" => s.listener.take(), "stored" => s.stored() },
    );
}

#[test]
fn a_write_loads_the_ghost_and_is_saved() {
    require_server!();
    let s = Server::new("lazy_ghosts_written");
    let one = s.tracked();
    s.update(1, php_array! { "count" => 8_i64 });
    assign(&one, "name", "written");
    s.dm().flush().unwrap();
    assert_recorded(
        "written",
        php_array! { "raw" => raw(&one), "log" => s.listener.take(), "stored" => s.stored() },
    );
}

#[test]
fn queries_load_the_managed_ghost_and_find_does_not() {
    require_server!();
    let s = Server::new("lazy_ghosts_find");
    let one = s.tracked();
    s.rename("foo");
    let found = s.find(1);
    assert_recorded(
        "find",
        php_array! {
            "same" => Arc::ptr_eq(&found, &one), "lazy" => lazy(&one), "log" => s.listener.take(),
        },
    );
    let repository = s.dm().get_repository(DOC).unwrap();
    let found = repository
        .find_one_by(&php_array! { "name" => "foo" }, None)
        .unwrap()
        .expect("a document");
    assert_recorded(
        "find_one_by",
        php_array! {
            "same" => Arc::ptr_eq(&found, &one), "lazy" => lazy(&one), "raw" => raw(&one),
            "log" => s.listener.take(),
        },
    );
}

#[test]
fn refresh_loads_the_ghost_without_its_initializer() {
    require_server!();
    let s = Server::new("lazy_ghosts_refresh");
    let one = s.tracked();
    s.rename("foo");
    s.dm().refresh(&one).unwrap();
    assert_recorded(
        "refresh",
        php_array! { "lazy" => lazy(&one), "raw" => raw(&one), "log" => s.listener.take() },
    );
}

#[test]
fn a_detached_ghost_takes_the_stored_values() {
    require_server!();
    let s = Server::new("lazy_ghosts_detached");
    let one = s.tracked();
    s.rename("foo");
    s.dm().clear().unwrap();
    let mut actual = php_array! { "lazy" => lazy(&one), "name" => read(&one, "name") };
    actual.insert("raw", Value::from(raw(&one)));
    actual.insert("contains", Value::from(s.contains(&one)));
    actual.insert("found", Value::from(raw(&s.find(1))));
    actual.insert("log", Value::from(s.listener.take()));
    assert_recorded("detached", actual);
}

#[test]
fn a_ghost_of_a_deleted_document_gets_its_values_back() {
    require_server!();
    let s = Server::new("lazy_ghosts_deleted");
    for case in ["managed", "cleared"] {
        let one = s.tracked();
        let collection = s.dm().get_document_collection(DOC).unwrap();
        collection
            .delete_one(
                &Value::Array(php_array! { "_id" => 1_i64 }),
                &PhpArray::new(),
            )
            .unwrap();
        if case == "cleared" {
            s.dm().clear().unwrap();
        }
        let name = read(&one, "name");
        let actual = php_array! {
            "name" => name, "raw" => raw(&one), "lazy" => lazy(&one),
            "contains" => s.contains(&one),
        };
        assert_eq!(
            at(&recorded("deleted"), case),
            Value::Array(actual),
            "{case}"
        );
    }
}

#[test]
fn a_ghost_is_removed_without_loading_it() {
    require_server!();
    let s = Server::new("lazy_ghosts_removed");
    let one = s.tracked();
    s.dm().remove(&one).unwrap();
    assert_recorded(
        "removed",
        php_array! { "lazy" => lazy(&one), "contains" => s.contains(&one) },
    );
    s.dm().flush().unwrap();
    assert_recorded(
        "removed_flush",
        php_array! { "lazy" => lazy(&one), "log" => s.listener.take(), "stored" => s.stored() },
    );
}

#[test]
fn change_sets_of_a_ghost() {
    require_server!();
    let s = Server::new("lazy_ghosts_change_sets");
    let one = s.tracked();
    let metadata = s.metadata();
    s.uow()
        .recompute_single_document_change_set(&metadata, &one)
        .unwrap();
    assert_recorded(
        "recompute",
        php_array! {
            "lazy" => lazy(&one), "change_set" => s.uow().get_document_change_set(&one),
        },
    );
    s.dm().detach(&one).unwrap();
    assert_recorded(
        "detach",
        php_array! { "lazy" => lazy(&one), "contains" => s.contains(&one) },
    );

    // The fields read before the one that loads the ghost (`count`, typed
    // and not nullable) are null, as in PHP.
    let one = s.tracked();
    s.uow().compute_change_set(&metadata, &one).unwrap();
    let change_set = s.uow().get_document_change_set(&one);
    let fields = PhpArray::list(change_set.keys().cloned().map(Value::from));
    assert_recorded(
        "compute",
        php_array! { "lazy" => lazy(&one), "change_set" => fields },
    );
}

#[test]
fn metadata_reads_and_writes_load_the_ghost() {
    require_server!();
    let s = Server::new("lazy_ghosts_metadata");
    let one = s.tracked();
    let metadata = s.metadata();
    let field = |name: &str| metadata.get_field_value(&one, name).unwrap();
    assert_recorded(
        "field_value_id",
        php_array! { "value" => field("id"), "lazy" => lazy(&one) },
    );
    let values = metadata.get_identifier_values(&one).unwrap();
    assert_recorded(
        "identifier_values",
        php_array! { "value" => values, "lazy" => lazy(&one) },
    );
    assert_recorded(
        "field_value",
        php_array! { "value" => field("name"), "lazy" => lazy(&one) },
    );

    let one = s.tracked();
    metadata
        .set_field_value(&one, "count", Value::Int(12))
        .unwrap();
    assert_recorded(
        "set_field_value",
        php_array! { "lazy" => lazy(&one), "raw" => raw(&one) },
    );

    let one = s.tracked();
    s.dm().initialize_object(&one).unwrap();
    assert_recorded(
        "initialize_object",
        php_array! { "lazy" => lazy(&one), "raw" => raw(&one), "log" => PhpArray::new() },
    );
}

#[test]
fn a_ghost_another_document_refers_to_is_not_loaded() {
    require_server!();
    let s = Server::new("lazy_ghosts_referenced");
    let (one, two) = s.fresh(true);
    track(s.dm(), &two);
    assign(&one, "name", "changed");
    s.dm().persist(&one).unwrap();
    s.dm().flush().unwrap();
    assert_recorded(
        "referenced",
        php_array! { "lazy" => lazy(&two), "log" => s.listener.take(), "stored" => s.stored() },
    );

    track(s.dm(), &one);
    let three = doc(3, "three");
    assign(&three, "ref", Value::Object(Arc::clone(&one)));
    s.dm().persist(&three).unwrap();
    s.dm().flush().unwrap();
    assert_recorded(
        "referenced_by_new",
        php_array! { "lazy" => lazy(&one), "log" => s.listener.take(), "stored" => s.stored() },
    );
}

#[test]
fn readonly_documents_are_loaded_again() {
    require_server!();
    let s = Server::new("lazy_ghosts_readonly");
    for class in [READONLY_DOC, FINAL_READONLY_DOC] {
        let document = new_object(class);
        assign(&document, "prop", 1_i64);
        assign(&document, "id", 1_i64);
        s.dm().persist(&document).unwrap();
        s.dm().flush().unwrap();
        track(s.dm(), &document);
        let mut actual = php_array! { "lazy" => lazy(&document) };
        actual.insert("prop", attempt_read(&document, "prop"));

        actual.insert("id", read(&document, "id"));

        actual.insert("lazy_after", Value::from(lazy(&document)));
        track(s.dm(), &document);
        let found = s.dm().get_repository(class).unwrap().find_all().unwrap();
        actual.insert(
            "find_all",
            Value::Array(php_array! {
                "same" => Arc::ptr_eq(&found[0], &document), "lazy" => lazy(&document),
                "raw" => raw(&document),
            }),
        );
        let short_name = class.trim_start_matches("Lazy\\");
        assert_eq!(
            at(&recorded("readonly_document"), short_name),
            Value::Array(actual),
            "{class}"
        );
    }
}

#[test]
fn a_reference_is_a_ghost() {
    require_server!();
    let s = Server::new("lazy_ghosts_reference");
    s.fresh(true);
    let dm = s.dm();
    dm.clear().unwrap();
    let reference = dm.get_reference(DOC, &Value::Int(1)).unwrap();
    let again = dm.get_reference(DOC, &Value::Int(1)).unwrap();
    assert_recorded(
        "reference",
        php_array! {
            "class" => reference.class(),
            "lazy" => lazy(&reference),
            "raw" => raw(&reference),
            "id" => read(&reference, "id"),
            "unmapped" => read(&reference, "unmapped"),
            "contains" => s.contains(&reference),
            "same" => Arc::ptr_eq(&again, &reference),
            "lazy_after" => lazy(&reference),
            "log" => s.listener.take(),
        },
    );

    let name = read(&reference, "name");
    let log = s.listener.take();
    let referenced = read(&reference, "ref");
    assert_recorded(
        "reference_read",
        php_array! {
            "name" => name, "lazy" => lazy(&reference), "log" => log,
            "ref" => read(object(&referenced), "id"), "ref_lazy" => lazy(object(&referenced)),
        },
    );
    dm.flush().unwrap();
    assert_recorded(
        "reference_flush",
        php_array! {
            "ref_lazy" => lazy(object(&referenced)), "log" => s.listener.take(),
            "stored" => s.stored(),
        },
    );

    dm.clear().unwrap();
    let one = s.find(1);
    assert_recorded(
        "reference_one",
        php_array! {
            "lazy" => lazy(object(&read(&one, "ref"))), "log" => s.listener.take(),
        },
    );
}

#[test]
fn a_reference_to_a_missing_document_stays_a_ghost() {
    require_server!();
    let s = Server::new("lazy_ghosts_missing");
    s.fresh(true);
    let dm = s.dm();
    dm.clear().unwrap();
    let missing = dm.get_reference(DOC, &Value::Int(42)).unwrap();
    let mut actual = php_array! { "error" => attempt_read(&missing, "name") };
    actual.insert("lazy", Value::from(lazy(&missing)));
    actual.insert("raw", Value::from(raw(&missing)));
    actual.insert("contains", Value::from(s.contains(&missing)));
    actual.insert("log", Value::from(s.listener.take()));
    actual.insert("set", attempt(ghost(&missing).assign("name", "x".into())));

    let initialized = dm.initialize_object(&missing);
    actual.insert("initialize", attempt(initialized.map(|()| Value::Null)));

    actual.insert("find", Value::from(Arc::ptr_eq(&s.find(42), &missing)));
    assert_recorded("missing", actual);
    dm.flush().unwrap();
    assert_eq!(recorded("missing_flush"), Value::Array(s.stored()));
    // `PhpObject::property()` has no way to throw.
    assert!(missing.property(b"name").is_none());

    let events = dm.get_event_manager();
    events.add_event_listener(&["documentNotFound"], Arc::new(DisableException));
    let name = read(&missing, "name");
    assert_recorded(
        "missing_allowed",
        php_array! {
            "name" => name, "lazy" => lazy(&missing), "id" => read(&missing, "id"),
            "raw" => raw(&missing),
        },
    );
}

#[test]
fn a_collection_loads_its_documents_and_keeps_the_missing_ones_lazy() {
    require_server!();
    let s = Server::new("lazy_ghosts_many");
    s.fresh(true);
    let references =
        [2_i64, 42, 1].map(|id| Value::Array(php_array! { "$ref" => "Doc", "$id" => id }));
    s.update(1, php_array! { "many" => PhpArray::list(references) });
    s.dm().clear().unwrap();
    let many = read(&s.find(1), "many");
    let many = object(&many).traverse().expect("a Traversable").unwrap();
    let elements = PhpArray::list(many.iter().map(|(_, element)| {
        let element = object(element);
        Value::Array(php_array! { "id" => read(element, "id"), "lazy" => lazy(element) })
    }));
    assert_eq!(
        at(&recorded("reference_many"), "elements"),
        Value::Array(elements)
    );
    assert_eq!(Value::from("two"), get(object(&many[0].1), "name"));
}

/// A reference does not keep its document manager alive, as PHP's closure
/// does.
#[test]
fn a_reference_outliving_its_document_manager_cannot_be_loaded() {
    declare();
    let t = TestCase::new("lazy_ghosts_outliving", &[DOC]);
    let reference = t.dm.get_reference(DOC, &Value::Int(1)).unwrap();
    drop(t);
    let error = ghost(&reference).read("name").expect_err("no manager");
    assert_eq!(
        "The DocumentManager is closed.",
        error.message.to_string_lossy()
    );
    assert!(lazy(&reference));
    assert_eq!(Value::Int(1), read(&reference, "id"));
}

/// `serialize($object)` and `ReflectionClass::initializeLazyObject()`
/// initialize a lazy ghost; the keys have the scope of the properties.
#[test]
fn a_lazy_ghost_is_initialized_when_it_is_serialized() {
    const CLASS: &str = "Lazy\\Serialized";
    declare_class_info(
        ClassInfo::class(CLASS)
            .property(PropertyInfo::new("open").default_value(Value::Null))
            .property(
                PropertyInfo::new("own")
                    .private()
                    .default_value(Value::Null),
            ),
    );
    let ghost = || {
        DocumentObject::new_lazy_ghost(CLASS, |object| {
            let document = DocumentObject::of(&**object).expect("a document");
            document.set("open", Value::Int(1));
            document.set("own", Value::Int(2));
            Ok(())
        })
        .expect("a declared class")
    };

    assert_eq!(
        Some(php_array!["open" => 1, "\0Lazy\\Serialized\0own" => 2]),
        ghost().magic_serialize()
    );

    let object = ghost();
    object.initialize_lazy().expect("the initializer");
    let document = DocumentObject::of(&*object).expect("a document");
    assert!(!document.is_uninitialized_lazy_object());
}

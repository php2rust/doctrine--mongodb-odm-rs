//! The shared helpers of upstream's `BaseTestCase`: the test document
//! manager (attribute mapping of the declared test documents, a database
//! of its own per test), the server the functional tests run against
//! (`DOCTRINE_MONGODB_SERVER`; skipped without it), and the declaration
//! of test document classes.
//!
//! Upstream: doctrine/mongodb-odm tests/Tests/BaseTestCase.php

use std::cell::RefCell;
use std::env;
use std::fmt::Debug;
use std::sync::{Arc, RwLockReadGuard};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_mongodb_odm::mapping::attribute_driver::AttributeDriver;
use php2rs_doctrine_mongodb_odm::mapping::attributes::{self, ClassAttributes};
use php2rs_doctrine_mongodb_odm::{Configuration, DocumentManager, ProxyFactory, object};
use php2rs_doctrine_persistence::mapping::driver::ClassNames;
use php2rs_doctrine_persistence::php_reflection::{self, ClassInfo, PropertyInfo, ReflectionClass};
use php2rs_mongodb_mongodb::Client;

use crate::php::test_case::shared_types;

/// `DOCTRINE_MONGODB_SERVER`, when set.
pub fn server() -> Option<String> {
    env::var("DOCTRINE_MONGODB_SERVER")
        .ok()
        .filter(|uri| !uri.is_empty())
}

/// `markTestSkipped()` for a functional test without a server.
#[macro_export]
macro_rules! require_server {
    () => {
        if $crate::support::server().is_none() {
            eprintln!("skipped: DOCTRINE_MONGODB_SERVER is not set");
            return;
        }
    };
}

/// A test's document manager, and the database it uses; the database is
/// dropped afterwards (`tearDown()`).
pub struct TestCase {
    /// `$this->dm`.
    pub dm: Arc<DocumentManager>,
    database: String,
    _types: SharedTypes,
}

/// The mapping types as they are: no converted test that changes them runs
/// at the same time. A thread locks them once, however many it holds.
struct SharedTypes;

thread_local! {
    static TYPES_LOCK: RefCell<(usize, Option<RwLockReadGuard<'static, ()>>)> =
        const { RefCell::new((0, None)) };
}

impl SharedTypes {
    fn lock() -> Self {
        TYPES_LOCK.with_borrow_mut(|(count, guard)| {
            *count += 1;
            guard.get_or_insert_with(shared_types);
        });
        Self
    }
}

impl Drop for SharedTypes {
    fn drop(&mut self) {
        TYPES_LOCK.with_borrow_mut(|(count, guard)| {
            *count -= 1;
            if *count == 0 {
                *guard = None;
            }
        });
    }
}

impl TestCase {
    /// `setUp()`: a document manager mapping `classes`, on a database
    /// named after the test (upstream shares `doctrine_odm_tests` between
    /// tests run one at a time; the tests here run in parallel).
    pub fn new(test: &str, classes: &[&str]) -> Self {
        let database = format!("odm_{}", test.replace("::", "_"))
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .take(40)
            .collect::<String>();
        // Names cut to the same start still differ.
        let hash = test.bytes().fold(5381_u32, |hash, byte| {
            hash.wrapping_mul(33) ^ u32::from(byte)
        });
        let database = format!("{database}_{hash:08x}");
        let types = SharedTypes::lock();
        let dm = create_test_document_manager(&database, classes);
        Self {
            dm,
            database,
            _types: types,
        }
    }
}

impl Drop for TestCase {
    fn drop(&mut self) {
        if server().is_some() {
            let _ = self
                .dm
                .get_client()
                .drop_database(&self.database, &PhpArray::new());
        }
    }
}

/// `getConfiguration()`.
pub fn get_configuration(database: &str, classes: &[&str]) -> Configuration {
    let mut config = Configuration::new();
    config.set_proxy_dir("/tmp/Proxies");
    config.set_proxy_namespace("Proxies");
    config.set_hydrator_dir("/tmp/Hydrators");
    config.set_hydrator_namespace("Hydrators");
    config.set_persistent_collection_dir("/tmp/PersistentCollections");
    config.set_persistent_collection_namespace("PersistentCollections");
    config.set_use_native_lazy_object(true);
    ProxyFactory::enable_tracking(true);
    config.set_default_db(database);
    config.set_metadata_driver_impl(Arc::new(AttributeDriver::with_class_locator(Arc::new(
        ClassNames::new(classes.iter().copied()),
    ))));
    config
}

/// `createTestDocumentManager()`.
pub fn create_test_document_manager(database: &str, classes: &[&str]) -> Arc<DocumentManager> {
    let uri = server().unwrap_or_else(|| "mongodb://127.0.0.1".to_owned());
    let client = Client::new(Some(&uri), &PhpArray::new(), &PhpArray::new()).expect("a client");
    DocumentManager::create(
        Some(client),
        Some(get_configuration(database, classes)),
        None,
    )
    .expect("a document manager")
}

/// Declares a test document class: its properties (untyped, `null` by
/// default) and its mapping attributes.
pub fn declare(
    class: &str,
    parent: Option<&str>,
    properties: &[&str],
    attributes: ClassAttributes,
) {
    let mut info = ClassInfo::class(class);
    if let Some(parent) = parent {
        info = info.extends(parent);
    }
    for property in properties {
        info = info.property(PropertyInfo::new(*property));
    }
    object::declare_class(info);
    attributes::register_attributes(attributes);
}

/// Declares a class with properties (and no mapping).
pub fn declare_class_info(info: ClassInfo) {
    object::declare_class(info);
}

/// `new $class()` (without a constructor).
pub fn new_object(class: &str) -> Object {
    ReflectionClass::new(class)
        .expect("a declared class")
        .new_instance_without_constructor()
        .expect("an instance")
}

/// `$object->$property = $value`.
pub fn set(object: &Object, property: &str, value: impl Into<Value>) {
    php_reflection::write_property(&**object, property, Some(value.into()))
        .expect("a writable property");
}

/// `$object->$property`.
pub fn get(object: &Object, property: &str) -> Value {
    php_reflection::read_property(&**object, property)
        .expect("a declared property")
        .expect("a readable property")
}

/// `$array[$key]`.
pub fn at(array: &Value, key: &str) -> Value {
    match array {
        Value::Array(array) => array.get(&key.into()).cloned().unwrap_or_default(),
        _ => Value::Null,
    }
}

/// `$array[$index]` of an array or an `ArrayAccess` collection.
pub fn index(value: &Value, index: i64) -> Value {
    match value {
        Value::Array(array) => array.get(&Key::Int(index)).cloned().unwrap_or_default(),
        Value::Object(object) => object
            .offset_get(&Value::Int(index))
            .expect("an ArrayAccess")
            .expect("an element"),
        _ => panic!("{value:?} is not an array"),
    }
}

/// `$object->$property[] = $value`.
pub fn append(object: &Object, property: &str, value: impl Into<Value>) {
    match get(object, property) {
        Value::Null => set(object, property, PhpArray::list([value.into()])),
        Value::Array(mut array) => {
            array.push(value.into()).expect("a free key");
            set(object, property, array);
        }
        Value::Object(collection) => collection
            .offset_set(None, value.into())
            .expect("an ArrayAccess")
            .expect("an added element"),
        other => panic!("{other:?} is not an array"),
    }
}

/// `unset($collection[$index])`, as `$collection->remove($index)`.
pub fn unset(collection: &Value, index: i64) {
    object(collection)
        .offset_unset(&Value::Int(index))
        .expect("an ArrayAccess")
        .expect("a removed element");
}

/// The object of `$value`.
pub fn object(value: &Value) -> &Object {
    value.as_object().expect("an object")
}

/// `isLazyObject($document)` of `$value`: made as a lazy object, loaded since
/// or not.
pub fn is_lazy_object(value: &Object) -> bool {
    ProxyFactory::is_lazy_object(value).expect("tracking is enabled")
}

/// `$this->dm->isUninitializedObject($object)`.
pub fn is_uninitialized(t: &TestCase, object: &Object) -> bool {
    t.dm.is_uninitialized_object(&Value::Object(Arc::clone(object)))
}

/// `$this->dm->flush(); $this->dm->clear();`.
pub fn flush_and_clear(t: &TestCase) {
    t.dm.flush().expect("a flush");
    t.dm.clear().expect("a clear");
}

/// `assertSame($expected, $actual)` for objects: the same instance.
pub fn assert_same(expected: &Object, actual: &Object) {
    assert!(
        Arc::ptr_eq(expected, actual),
        "{expected:?} and {actual:?} are not the same instance"
    );
}

/// The class of a thrown exception and its message.
pub fn thrown(result: Result<impl Debug, Thrown>) -> (String, String) {
    let error = result.expect_err("an exception");
    (error.class, error.message.to_string_lossy().into_owned())
}

/// `count($value)` of an array or a `Countable` collection.
pub fn count(value: &Value) -> usize {
    match value {
        Value::Array(array) => array.len(),
        Value::Object(object) => {
            usize::try_from(object.php_count().expect("a Countable").expect("a count"))
                .expect("a count")
        }
        _ => panic!("{value:?} is not countable"),
    }
}

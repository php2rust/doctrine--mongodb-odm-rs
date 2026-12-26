//! `BaseTestCase`: a test with a document manager of its own.
//!
//! Upstream: doctrine/mongodb-odm tests/Tests/BaseTestCase.php

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard};

use php2rs_compatibility_tools::value::PhpObject;
use php2rs_compatibility_tools::value::version::version_compare;
use php2rs_doctrine_mongodb_odm::mapping::attribute_driver::AttributeDriver;
use php2rs_doctrine_mongodb_odm::{Configuration, DocumentManager, ProxyFactory};
use php2rs_doctrine_persistence::mapping::driver::ClassNames;
use php2rs_mongodb_mongodb::Client;

use super::objects::{ConfigurationHandle, EventManagerHandle, IntoPhp, native};
use super::{Php, PhpArray, R, Step, Thrown, ToValue, Value, args, array, new, ops, param, text};
/// `DOCTRINE_MONGODB_SERVER`, when set.
pub use crate::support::server;

type Method<T> = fn(&Case, &[Value]) -> R<T>;

/// What a class of tests overrides of `BaseTestCase`.
#[derive(Debug, Clone, Copy)]
pub struct TestClass {
    pub name: &'static str,
    /// `extends BaseTestCase`: there is a server and a document manager.
    pub base: bool,
    pub set_up: Method<Value>,
    pub tear_down: Method<Value>,
    pub configuration: Method<Value>,
    pub metadata_driver: Method<Value>,
    pub document_manager: Method<Value>,
    pub allows_transactions: bool,
    /// Sets the properties with a default value.
    pub properties: Method<Value>,
    /// The methods that the class has instead of those of its parent.
    pub methods: &'static [(&'static str, Method<Value>)],
}

impl TestClass {
    /// `extends BaseTestCase`.
    pub const BASE: Self = Self {
        name: "",
        base: true,
        set_up: setUp,
        tear_down: tearDown,
        configuration: getConfiguration,
        metadata_driver: createMetadataDriverImpl,
        document_manager: createTestDocumentManager,
        allows_transactions: true,
        properties: nothing,
        methods: &[],
    };

    /// `extends TestCase`.
    pub const PLAIN: Self = Self {
        base: false,
        set_up: nothing,
        tear_down: nothing,
        ..Self::BASE
    };
}

fn nothing(_: &Case, _: &[Value]) -> R {
    Ok(Value::Null)
}

/// `$this` of a test.
#[derive(Debug, Clone)]
pub struct Case(Arc<Inner>);

#[derive(Debug)]
struct Inner {
    class: &'static TestClass,
    database: String,
    properties: Mutex<HashMap<String, Value>>,
}

thread_local! {
    static DATABASE: RefCell<String> = RefCell::default();
    /// The server has one fail point: a test that sets it keeps it.
    static FAIL_POINT: RefCell<Option<MutexGuard<'static, ()>>> = const { RefCell::new(None) };
}

static FAIL_POINTS: Mutex<()> = Mutex::new(());

/// The field types are global: the tests that change them run alone.
static TYPES: RwLock<()> = RwLock::new(());

/// Keeps the types as they are.
pub fn shared_types() -> RwLockReadGuard<'static, ()> {
    TYPES.read().unwrap_or_else(PoisonError::into_inner)
}

/// Such tests.
const CHANGE_TYPES: [&str; 5] = [
    "DocumentPersisterTest",
    "CustomTypeTest",
    "CustomMappingTest",
    "CustomFieldMappingTest",
    "GH2789Test",
];

/// `DOCTRINE_MONGODB_DATABASE`: every test has its own.
pub fn database() -> String {
    DATABASE.with_borrow(Clone::clone)
}

const SKIPPED: &str = "PHPUnit\\Framework\\SkippedTest";

/// Runs one test.
#[track_caller]
pub fn run(class: &'static TestClass, test: &str, body: impl Fn(&Case) -> R<()>) {
    run_set(class, test, "", |this| body(this));
}

/// Runs a test with each set of its data provider.
#[track_caller]
pub fn run_with(
    class: &'static TestClass,
    test: &str,
    providers: &[Method<Value>],
    body: impl Fn(&Case, &[Value]) -> R<()>,
) {
    if class.base && server().is_none() {
        eprintln!("skipped: DOCTRINE_MONGODB_SERVER is not set");
        return;
    }
    let case = Case::new(class, test);
    let sets: Vec<_> = providers
        .iter()
        .flat_map(|provider| match provider(&case, &[]) {
            Ok(sets) => sets.each().unwrap(),
            Err(thrown) => panic!("the data provider threw {thrown}"),
        })
        .collect();
    assert!(!sets.is_empty(), "the data provider gives nothing");
    for (name, arguments) in sets {
        let arguments = arguments.each().unwrap();
        let arguments: Vec<Value> = arguments.into_iter().map(|(_, value)| value).collect();
        run_set(class, test, &format!(" with data set {name:?}"), |this| {
            body(this, &arguments)
        });
    }
}

#[track_caller]
fn run_set(class: &'static TestClass, test: &str, set: &str, body: impl Fn(&Case) -> R<()>) {
    if class.base && server().is_none() {
        eprintln!("skipped: DOCTRINE_MONGODB_SERVER is not set");
        return;
    }
    eprintln!("{}::{test}{set}", class.name);
    let short = class.name.rsplit('\\').next().unwrap();
    let atlas = ATLAS.contains(&short)
        || (short.ends_with("CommandTest") && test.ends_with("IncludesSearchIndex"));
    if atlas && std::env::var("DOCTRINE_MONGODB_ATLAS").is_err() {
        eprintln!("skipped: DOCTRINE_MONGODB_ATLAS is not set");
        return;
    }
    let (mut _shared, mut _alone) = (None, None);
    if CHANGE_TYPES.contains(&short) {
        _alone = Some(TYPES.write().unwrap_or_else(PoisonError::into_inner));
    } else {
        _shared = Some(shared_types());
    }
    let _released = FailPoint;
    let _types = _alone.is_some().then_some(DefaultTypes);
    let this = Case::new(class, test);
    let result = (class.properties)(&this, &[])
        .and_then(|_| (class.set_up)(&this, &[]))
        .and_then(|_| body(&this))
        .and_then(|()| (class.tear_down)(&this, &[]));
    match result {
        Ok(_) => {}
        Err(thrown) if thrown.class == SKIPPED => eprintln!("skipped: {}", thrown.message),
        Err(thrown) => panic!("{}::{test}{set} threw {thrown}", class.name),
    }
}

/// Forgets the types that a test added.
struct DefaultTypes;

impl Drop for DefaultTypes {
    fn drop(&mut self) {
        php2rs_doctrine_mongodb_odm::types::reset_types();
    }
}

/// Upstream's tests of the group `atlas` (and one of each command): they need a server with Atlas
/// Search.
const ATLAS: [&str; 3] = [
    "AtlasSearchTest",
    "SchemaManagerWaitForSearchIndexesTest",
    "VectorSearchTest",
];

/// Gives the fail point back at the end of a test.
struct FailPoint;

impl Drop for FailPoint {
    fn drop(&mut self) {
        FAIL_POINT.set(None);
    }
}

impl Case {
    fn new(class: &'static TestClass, test: &str) -> Self {
        super::bases::declare();
        crate::upstream::declare();
        let short = class.name.rsplit('\\').next().unwrap();
        // The longest name of a database is 63 bytes.
        let hash = format!("{}::{test}", class.name)
            .bytes()
            .fold(5381_u32, |hash, byte| {
                hash.wrapping_mul(33) ^ u32::from(byte)
            });
        let name: String = format!("{short}_{test}").chars().take(48).collect();
        let database = format!("{name}_{hash:08x}");
        DATABASE.set(database.clone());
        Self(Arc::new(Inner {
            class,
            database,
            properties: Mutex::default(),
        }))
    }

    /// `$this->$name(...$arguments)`: the method of the class of the test,
    /// where its parent calls it.
    pub fn call(&self, name: &str, arguments: &[Value]) -> R {
        let class = self.0.class;
        let method = match name {
            "getConfiguration" => class.configuration,
            "createTestDocumentManager" => class.document_manager,
            "createMetadataDriverImpl" => class.metadata_driver,
            _ => class
                .methods
                .iter()
                .find(|(method, _)| *method == name)
                .map(|(_, method)| *method)
                .unwrap_or_else(|| panic!("{} has no method {name}()", class.name)),
        };
        method(self, arguments)
    }

    /// `unset($this->$name[...])`.
    pub fn unset(&self, steps: &[Step]) -> R<()> {
        let [Step::Property(name), steps @ ..] = steps else {
            panic!("a property of the test comes first");
        };
        if steps.is_empty() {
            return self.set(name, Value::Null);
        }
        let mut property = self.get(name)?;
        property.unset(steps)?;
        self.set(name, property)
    }

    /// `$this->$name`.
    pub fn get(&self, name: &str) -> R {
        Ok(self
            .0
            .properties
            .lock()
            .unwrap()
            .get(name)
            .cloned()
            .unwrap_or_default())
    }

    /// `$this->$name = $value`.
    pub fn set(&self, name: &str, value: impl ToValue) -> R<()> {
        self.0
            .properties
            .lock()
            .unwrap()
            .insert(name.to_owned(), value.to_value());
        Ok(())
    }

    /// `$this->$name[...] = $value`.
    pub fn write(&self, steps: &[Step], value: impl ToValue) -> R<()> {
        let [Step::Property(name), steps @ ..] = steps else {
            panic!("a property of the test comes first");
        };
        let mut property = self.get(name)?;
        property.write(steps, value)?;
        self.set(name, property)
    }

    pub fn dm(&self) -> Value {
        self.get("dm").unwrap()
    }

    pub fn uow(&self) -> Value {
        self.get("uow").unwrap()
    }
}

/// `$this` as a value: a listener of events.
impl PhpObject for Case {
    fn class(&self) -> &str {
        self.0.class.name
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<R> {
        let methods = self.0.class.methods.iter();
        let (_, method) = methods
            .into_iter()
            .find(|(method, _)| method.eq_ignore_ascii_case(name))?;
        Some(method(self, arguments))
    }
}

impl ToValue for Case {
    fn to_value(&self) -> Value {
        Value::new_object(self.clone())
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        let Some(manager) = self.properties.get_mut().unwrap().remove("dm") else {
            return;
        };
        if let Some(manager) = native::<Arc<DocumentManager>>(&manager)
            && server().is_some()
        {
            let _ = manager
                .get_client()
                .drop_database(&self.database, &PhpArray::new());
        }
    }
}

/// `DocumentManager::create($client, $config, $eventManager)`.
pub fn create(a: &[Value]) -> R {
    let client = super::child_classes::client(&param(a, 0))?;
    let configuration = param(a, 1);
    let configuration =
        native::<ConfigurationHandle>(&configuration).map(|handle| handle.read(Clone::clone));
    let events = param(a, 2);
    let events = native::<EventManagerHandle>(&events).map(|handle| handle.0.clone());
    DocumentManager::create(client, configuration, events)?.into_php()
}

/// `parent::setUp()`.
pub fn setUp(this: &Case, _: &[Value]) -> R {
    let manager = (this.0.class.document_manager)(this, &[])?;
    this.set("uow", manager.call("getUnitOfWork", &[])?)?;
    this.set("dm", manager)?;
    Ok(Value::Null)
}

/// `parent::tearDown()`: the database goes with the test.
pub fn tearDown(_: &Case, _: &[Value]) -> R {
    Ok(Value::Null)
}

/// `static::getConfiguration()`.
pub fn staticConfiguration(this: &Case, a: &[Value]) -> R {
    (this.0.class.configuration)(this, a)
}

/// `static::createMetadataDriverImpl()`.
pub fn staticMetadataDriver(this: &Case, a: &[Value]) -> R {
    (this.0.class.metadata_driver)(this, a)
}

/// `BaseTestCase::getConfiguration()`.
pub fn getConfiguration(this: &Case, _: &[Value]) -> R {
    let mut config = Configuration::new();
    config.set_proxy_dir("/tmp/Proxies");
    config.set_proxy_namespace("Proxies");
    config.set_hydrator_dir("/tmp/Hydrators");
    config.set_hydrator_namespace("Hydrators");
    config.set_persistent_collection_dir("/tmp/PersistentCollections");
    config.set_persistent_collection_namespace("PersistentCollections");
    config.set_use_native_lazy_object(true);
    ProxyFactory::enable_tracking(true);
    config.set_default_db(&database());
    config.set_use_transactional_flush(this.0.class.allows_transactions && server().is_some());
    let config = ConfigurationHandle::new(config).into_php()?;
    config.call(
        "setMetadataDriverImpl",
        &[(this.0.class.metadata_driver)(this, &[])?],
    )?;
    let filter = "Doctrine\\ODM\\MongoDB\\Tests\\Query\\Filter\\Filter";
    config.call("addFilter", args!["testFilter", filter])?;
    config.call("addFilter", args!["testFilter2", filter])?;
    Ok(config)
}

/// `BaseTestCase::createMetadataDriverImpl()`: the attributes of the
/// classes of `tests/Documents`.
pub fn createMetadataDriverImpl(_: &Case, _: &[Value]) -> R {
    super::bases::attribute_driver()
}

/// `BaseTestCase::createTestDocumentManager()`.
pub fn createTestDocumentManager(this: &Case, _: &[Value]) -> R {
    let config = staticConfiguration(this, &[])?;
    create(&[client(this)?, config])
}

/// `new Client(self::getUri())`. The name of the application lets a fail
/// point stop the commands of this test only.
pub fn client(_: &Case) -> R {
    new(
        "MongoDB\\Client",
        args![server(), array! { "appName" => database() }],
    )
}

/// `BaseTestCase::getUri()`.
pub fn getUri(_: &Case, _: &[Value]) -> R {
    // The fail points are for the commands of this application only.
    Ok(server()
        .map(|uri| {
            let separator = if uri.contains('?') { "&" } else { "/?" };
            format!("{uri}{separator}appName={}", database())
        })
        .to_value())
}

/// `$this->markTestSkipped($message)`.
pub fn markTestSkipped(_: &Case, a: &[Value]) -> R {
    Err(Thrown::new(SKIPPED, text(&param(a, 0)), 0))
}

fn skip(message: &str) -> R {
    Err(Thrown::new(SKIPPED, message, 0))
}

pub fn getServerVersion(this: &Case, _: &[Value]) -> R {
    let database = this
        .dm()
        .call("getClient", &[])?
        .call("getDatabase", args![database()])?;
    let info = database.call("command", args![array! { "buildInfo" => 1 }])?;
    let (_, info) = info.each()?.remove(0);
    info.at("version")
}

fn transactional(this: &Case) -> R<bool> {
    let config = this.dm().call("getConfiguration", &[])?;
    Ok(config.call("isTransactionalFlushEnabled", &[])?.is_truthy())
}

pub fn supportsTransactions(_: &Case, _: &[Value]) -> R {
    Ok(server().is_some().into())
}

pub fn skipTestIfNoTransactionSupport(_: &Case, _: &[Value]) -> R {
    Ok(Value::Null)
}

pub fn skipTestIfTransactionalFlushDisabled(this: &Case, _: &[Value]) -> R {
    if transactional(this)? {
        return Ok(Value::Null);
    }
    skip("Test only applies when transactional flush is enabled")
}

pub fn skipTestIfTransactionalFlushEnabled(this: &Case, _: &[Value]) -> R {
    if transactional(this)? {
        return skip("Test is not compatible with transactional flush");
    }
    Ok(Value::Null)
}

fn is_sharded(this: &Case, class: &Value) -> R<bool> {
    let commands = this
        .dm()
        .call("getDocumentDatabase", args![class])?
        .call("command", args![array! { "listCommands" => true }])?;
    let (_, commands) = commands.each()?.remove(0);
    Ok(!commands.at("commands")?.at("shardCollection")?.is_null())
}

pub fn skipTestIfNotSharded(this: &Case, a: &[Value]) -> R {
    if is_sharded(this, &a[0])? {
        return Ok(Value::Null);
    }
    skip("Test skipped because server does not support sharding")
}

pub fn skipTestIfSharded(this: &Case, a: &[Value]) -> R {
    if is_sharded(this, &a[0])? {
        return skip("Test does not apply on sharded clusters");
    }
    Ok(Value::Null)
}

pub fn skipTestIfQueryableEncryptionNotSupported(_: &Case, _: &[Value]) -> R {
    skip("Queryable Encryption test requires MongoDB Atlas or Enterprise")
}

/// `requireVersion($installed, $required, $operator, $message)`.
pub fn requireVersion(_: &Case, a: &[Value]) -> R {
    let order = version_compare(text(&a[0]).as_bytes(), text(&a[1]).as_bytes());
    let unwanted = match text(&a[2]).as_str() {
        "<" => order < 0,
        ">=" => order >= 0,
        other => panic!("version_compare() with {other}"),
    };
    if unwanted {
        return skip(&text(&a[3]));
    }
    Ok(Value::Null)
}

pub fn skipOnMongoDB42(this: &Case, a: &[Value]) -> R {
    requireVersion(
        this,
        args![getServerVersion(this, &[])?, "4.2.0", ">=", a[0]],
    )
}

pub fn requireMongoDB42(this: &Case, a: &[Value]) -> R {
    requireVersion(
        this,
        args![getServerVersion(this, &[])?, "4.2.0", "<", a[0]],
    )
}

pub fn requireMongoDB63(this: &Case, a: &[Value]) -> R {
    requireVersion(
        this,
        args![getServerVersion(this, &[])?, "6.3.0", "<", a[0]],
    )
}

/// `createFailPoint($failCommand, $transient, $times)`, for the commands
/// of this test only.
pub fn createFailPoint(this: &Case, a: &[Value]) -> R {
    let labels = if param(a, 1).is_truthy() {
        array!["TransientTransactionError"]
    } else {
        array![]
    };
    let times = a.get(2).map_or(1, ops::to_int);
    if FAIL_POINT.with_borrow(Option::is_none) {
        let guard = FAIL_POINTS.lock().unwrap_or_else(PoisonError::into_inner);
        FAIL_POINT.set(Some(guard));
    }
    this.dm()
        .call("getClient", &[])?
        .call("getDatabase", args!["admin"])?
        .call(
            "command",
            args![array! {
                "configureFailPoint" => "failCommand",
                "mode" => array! { "times" => times },
                "data" => array! {
                    "errorCode" => 192,
                    "errorLabels" => labels,
                    "failCommands" => array![a[0]],
                    "appName" => database(),
                },
            }],
        )
}

/// `self::isLazyObject($document)`.
pub fn isLazyObject(_: &Case, a: &[Value]) -> R {
    Ok(ProxyFactory::is_lazy_object(a[0].object())?.into())
}

/// `self::assertArraySubset($subset, $array)`.
#[track_caller]
pub fn assertArraySubset(_: &Case, a: &[Value]) -> R {
    for (key, value) in a[0].each()? {
        super::assert_array_has_key(&key, &a[1]);
        super::assert_equals(value, a[1].at(key)?);
    }
    Ok(Value::Null)
}

/// `createFailPoint()`, as some tests spell it.
pub fn createFailpoint(this: &Case, a: &[Value]) -> R {
    createFailPoint(this, a)
}

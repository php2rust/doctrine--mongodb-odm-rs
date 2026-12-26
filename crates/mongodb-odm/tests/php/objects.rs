//! The library's Rust objects as PHP objects: each has the class and the
//! methods of its PHP counterpart, by name.
//!
//! Upstream: none

use std::fmt;
use std::sync::{Arc, LazyLock, Mutex};

use php2rs_compatibility_tools::value::stream::Resource;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value, ops};
use php2rs_doctrine_event_manager::{
    EventArgs, EventListener, EventManagerInterface, EventSubscriber, ListenerError,
};
use php2rs_doctrine_mongodb_odm::id::GeneratorObject;
use php2rs_doctrine_mongodb_odm::iterator::{
    CachingIterator, IterableResult, ResultIterator, ResultIteratorObject,
};
use php2rs_doctrine_mongodb_odm::mapping::class_metadata::{ClassMetadata, ClassMetadataInfo};
use php2rs_doctrine_mongodb_odm::mapping::class_metadata_factory::ClassMetadataFactory;
use php2rs_doctrine_mongodb_odm::persistent_collection::PersistentCollection;
use php2rs_doctrine_mongodb_odm::persisters::collection_persister::CollectionPersister;
use php2rs_doctrine_mongodb_odm::persisters::document_persister::DocumentPersister;
use php2rs_doctrine_mongodb_odm::persisters::persistence_builder::PersistenceBuilder;
use php2rs_doctrine_mongodb_odm::query::{self, BsonFilter, FilterCollection, QueryResult};
use php2rs_doctrine_mongodb_odm::repository::RepositoryObject;
use php2rs_doctrine_mongodb_odm::schema_manager::SchemaManager;
use php2rs_doctrine_mongodb_odm::types::TypeRef;
use php2rs_doctrine_mongodb_odm::unit_of_work::{Hints, UnitOfWork};
use php2rs_doctrine_mongodb_odm::{Configuration, DocumentManager, DocumentRepository, event};
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_mongodb_mongodb::gridfs::Bucket;
use php2rs_mongodb_mongodb::model::{CollectionInfo, DatabaseInfo, IndexInfo, ResultCursor};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver;
use php2rs_mongodb_mongodb::{
    Client, Collection, Database, DeleteResult, InsertManyResult, InsertOneResult, UpdateResult,
};

use super::{Php, R, ToValue, args, text};

static NULL: Value = Value::Null;
static EMPTY: LazyLock<PhpArray> = LazyLock::new(PhpArray::new);

/// A PHP argument as the Rust type of a parameter.
pub trait FromArgument<'a>: Sized {
    fn from_argument(value: Option<&'a Value>) -> R<Self>;
}

fn type_error<T>(expected: &str, value: Option<&Value>) -> R<T> {
    Err(Thrown::new(
        "TypeError",
        format!(
            "Argument must be of type {expected}, {} given",
            value.map_or_else(|| "none".to_owned(), Value::debug_type)
        ),
        0,
    ))
}

macro_rules! from_argument {
    ($($type:ty, $name:literal, $($pattern:pat => $result:expr),+;)*) => {
        $(impl<'a> FromArgument<'a> for $type {
            fn from_argument(value: Option<&'a Value>) -> R<Self> {
                match value {
                    $($pattern => Ok($result),)+
                    other => type_error($name, other),
                }
            }
        })*
    };
}

from_argument! {
    &'a str, "string", Some(Value::String(string)) => string.to_str().unwrap();
    String, "string", Some(Value::String(string)) => string.to_string_lossy().into_owned();
    bool, "bool", Some(Value::Bool(bool)) => *bool, None => false;
    i64, "int", Some(Value::Int(int)) => *int, None => 0;
    f64, "float", Some(number @ (Value::Int(_) | Value::Float(_))) => ops::to_float(number);
    &'a PhpArray, "array", Some(Value::Array(array)) => array, None => &EMPTY;
    PhpArray, "array", Some(Value::Array(array)) => array.clone(), None => PhpArray::new();
    &'a Object, "object", Some(Value::Object(object)) => object;
    Object, "object", Some(Value::Object(object)) => object.clone();
}

fn value_of(value: Option<&Value>) -> &Value {
    value.unwrap_or(&NULL)
}

impl<'a> FromArgument<'a> for &'a Value {
    fn from_argument(value: Option<&'a Value>) -> R<Self> {
        Ok(value_of(value))
    }
}

impl FromArgument<'_> for Value {
    fn from_argument(value: Option<&Value>) -> R<Self> {
        Ok(value_of(value).clone())
    }
}

impl<'a, T: FromArgument<'a>> FromArgument<'a> for Option<T> {
    fn from_argument(value: Option<&'a Value>) -> R<Self> {
        value
            .filter(|value| !value.is_null())
            .map(|value| T::from_argument(Some(value)))
            .transpose()
    }
}

impl<'a, T: FromArgument<'a>> FromArgument<'a> for Vec<T> {
    fn from_argument(value: Option<&'a Value>) -> R<Self> {
        <&PhpArray>::from_argument(value)?
            .values()
            .map(|value| T::from_argument(Some(value)))
            .collect()
    }
}

impl<'a, T: FromArgument<'a>> FromArgument<'a> for Vec<(String, T)> {
    fn from_argument(value: Option<&'a Value>) -> R<Self> {
        <&PhpArray>::from_argument(value)?
            .iter()
            .map(|(key, value)| Ok((text(&key.to_value()), T::from_argument(Some(value))?)))
            .collect()
    }
}

impl<'a> FromArgument<'a> for &'a Arc<ClassMetadata> {
    fn from_argument(value: Option<&'a Value>) -> R<Self> {
        match value.and_then(|value| native::<Arc<ClassMetadata>>(value)) {
            Some(metadata) => Ok(metadata),
            None => type_error("ClassMetadata", value),
        }
    }
}

impl<'a> FromArgument<'a> for &'a ClassMetadata {
    fn from_argument(value: Option<&'a Value>) -> R<Self> {
        <&Arc<ClassMetadata>>::from_argument(value).map(|metadata| &**metadata)
    }
}

impl FromArgument<'_> for Arc<dyn PersistenceClassMetadata> {
    fn from_argument(value: Option<&Value>) -> R<Self> {
        Ok(<Arc<ClassMetadata>>::from_argument(value)?)
    }
}

impl FromArgument<'_> for Arc<ClassMetadata> {
    fn from_argument(value: Option<&Value>) -> R<Self> {
        <&Self>::from_argument(value).cloned()
    }
}

impl<'a> FromArgument<'a> for &'a PersistentCollection {
    fn from_argument(value: Option<&'a Value>) -> R<Self> {
        match value.and_then(PersistentCollection::of) {
            Some(collection) => Ok(collection),
            None => type_error("PersistentCollection", value),
        }
    }
}

impl<'a> FromArgument<'a> for &'a Hints {
    fn from_argument(value: Option<&'a Value>) -> R<Self> {
        // The hints of a test live as long as the test.
        Ok(Box::leak(Box::new(Hints::from_argument(value)?)))
    }
}

impl FromArgument<'_> for Hints {
    fn from_argument(value: Option<&Value>) -> R<Self> {
        let hints: Option<&PhpArray> = argument(std::slice::from_ref(value_of(value)), 0)?;
        Ok(Self::from_array(hints.unwrap_or(&EMPTY)))
    }
}

/// The argument at an index, as the type that the method takes.
pub fn argument<'a, T: FromArgument<'a>>(arguments: &'a [Value], index: usize) -> R<T> {
    T::from_argument(arguments.get(index))
}

/// What a Rust method gives, as PHP sees it.
pub trait IntoPhp {
    fn into_php(self) -> R;
}

impl<T: IntoPhp> IntoPhp for R<T> {
    fn into_php(self) -> R {
        self?.into_php()
    }
}

impl IntoPhp for () {
    fn into_php(self) -> R {
        Ok(Value::Null)
    }
}

impl<T: IntoPhp> IntoPhp for Option<T> {
    fn into_php(self) -> R {
        self.map_or(Ok(Value::Null), IntoPhp::into_php)
    }
}

impl<T: IntoPhp> IntoPhp for Vec<T> {
    fn into_php(self) -> R {
        let values: R<Vec<Value>> = self.into_iter().map(IntoPhp::into_php).collect();
        Ok(Value::Array(PhpArray::list(values?)))
    }
}

impl<T: Clone + IntoPhp> IntoPhp for &[T] {
    fn into_php(self) -> R {
        self.to_vec().into_php()
    }
}

macro_rules! into_php {
    ($($type:ty),*) => {
        $(impl IntoPhp for $type {
            fn into_php(self) -> R {
                Ok(self.to_value())
            }
        })*
    };
}

into_php!(
    Value, &Value, bool, i64, usize, String, &str, PhpArray, &PhpArray, Object, &Object
);

impl<T: IntoPhp> IntoPhp for (String, T) {
    fn into_php(self) -> R {
        Ok(args![self.0, self.1.into_php()?].to_vec().to_value())
    }
}

macro_rules! library_objects {
    ($($type:ty),* $(,)?) => {
        $(impl IntoPhp for $type {
            fn into_php(self) -> R {
                Ok(self.object())
            }
        }

        impl IntoPhp for &$type {
            fn into_php(self) -> R {
                Ok(self.clone().object())
            }
        })*
    };
}

library_objects!(
    driver::ReadConcern,
    driver::ReadPreference,
    driver::WriteConcern,
    driver::Manager,
);

impl IntoPhp for driver::Cursor {
    fn into_php(self) -> R {
        Ok(self.object())
    }
}

impl IntoPhp for ResultCursor {
    fn into_php(self) -> R {
        Ok(self.object())
    }
}

impl IntoPhp for php2rs_mongodb_mongodb::model::CachingIterator {
    fn into_php(self) -> R {
        Ok(self.object())
    }
}

impl IntoPhp for driver::Session {
    fn into_php(self) -> R {
        Ok(Value::new_object(self))
    }
}

impl IntoPhp for Resource {
    fn into_php(self) -> R {
        Ok(Value::Resource(self))
    }
}

/// Pairs by name, as an array.
pub fn by_name<T: IntoPhp>(pairs: impl IntoIterator<Item = (String, T)>) -> R {
    let pairs: R<PhpArray> = pairs
        .into_iter()
        .map(|(name, value)| Ok((Key::from(name.as_str()), value.into_php()?)))
        .collect();
    Ok(Value::Array(pairs?))
}

/// A Rust type that stands for a PHP class.
pub trait Native: fmt::Debug + Send + Sync + Sized + 'static {
    /// The class.
    fn class_name(&self) -> String;

    /// The parents and the interfaces.
    fn parents(&self) -> &'static [&'static str] {
        &[]
    }

    /// The address that all the handles of one object share.
    fn address(&self) -> Option<usize> {
        None
    }

    fn call(&self, this: &Value, name: &str, arguments: &[Value]) -> Option<R>;

    fn get(&self, _name: &str) -> Option<R> {
        None
    }

    fn set(&self, _name: &str, _value: &Value) -> Option<R<()>> {
        None
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn pairs(&self) -> Option<R<Vec<(Value, Value)>>> {
        None
    }

    fn text(&self) -> Option<String> {
        None
    }
}

/// The PHP object of a [`Native`].
#[derive(Debug)]
pub struct NativeObject<T> {
    class: String,
    pub inner: T,
}

trait AnyNative: Send + Sync {
    fn call(&self, this: &Value, name: &str, arguments: &[Value]) -> Option<R>;
    fn get(&self, name: &str) -> Option<R>;
    fn set(&self, name: &str, value: &Value) -> Option<R<()>>;
    fn address(&self) -> Option<usize>;
}

impl<T: Native> AnyNative for NativeObject<T> {
    fn call(&self, this: &Value, name: &str, arguments: &[Value]) -> Option<R> {
        self.inner.call(this, name, arguments)
    }

    fn get(&self, name: &str) -> Option<R> {
        self.inner.get(name)
    }

    fn set(&self, name: &str, value: &Value) -> Option<R<()>> {
        self.inner.set(name, value)
    }

    fn address(&self) -> Option<usize> {
        self.inner.address()
    }
}

impl<T: Native> PhpObject for NativeObject<T> {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        self.inner.properties()
    }

    fn instance_of(&self, class: &str) -> bool {
        self.inner
            .parents()
            .iter()
            .any(|parent| parent.eq_ignore_ascii_case(class))
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<R> {
        self.inner.call(&Value::Null, name, arguments)
    }

    fn traverse(&self) -> Option<R<Vec<(Value, Value)>>> {
        self.inner.pairs()
    }

    fn to_php_string(&self) -> Option<php2rs_compatibility_tools::value::PhpString> {
        self.inner.text().map(Into::into)
    }
}

impl<T: Native> IntoPhp for T {
    fn into_php(self) -> R {
        Ok(Value::new_object(NativeObject {
            class: self.class_name(),
            inner: self,
        }))
    }
}

macro_rules! by_reference {
    ($($type:ty),*) => {
        $(impl IntoPhp for &$type {
            fn into_php(self) -> R {
                self.clone().into_php()
            }
        })*
    };
}

by_reference!(
    Arc<DocumentManager>,
    Arc<ClassMetadata>,
    Client,
    CollectionInfo,
    Collection,
    DatabaseInfo
);

impl IntoPhp for Arc<dyn PersistenceClassMetadata> {
    fn into_php(self) -> R {
        let class: Arc<dyn std::any::Any + Send + Sync> = self;
        class.downcast::<ClassMetadata>().unwrap().into_php()
    }
}

/// The PHP object of a Rust object.
pub fn wrap(object: impl Native) -> Value {
    object.into_php().unwrap()
}

/// The Rust object of a PHP object.
pub fn native<T: Native>(value: &Value) -> Option<&T> {
    value
        .as_object()?
        .downcast_ref::<NativeObject<T>>()
        .map(|object| &object.inner)
}

macro_rules! any_native {
    ($($type:ty),* $(,)?) => {
        fn any(object: &Object) -> Option<&dyn AnyNative> {
            $(if let Some(object) = object.downcast_ref::<NativeObject<$type>>() {
                return Some(object);
            })*
            None
        }
    };
}

any_native!(
    super::library::Iter,
    super::library::PartHandle,
    super::library::PrimerHandle,
    super::library::GeneratorHandle,
    super::bases::DriverHandle,
    super::bases::AccessorHandle,
    super::bases::ExpressionHandle,
    super::bases::BuilderHandle,
    super::bases::CriteriaHandle,
    super::bases::VisitorHandle,
    super::bases::MergerHandle,
    super::bases::ReflectionFieldsHandle,
    php2rs_doctrine_mongodb_odm::apm::CommandLogger,
    php2rs_doctrine_mongodb_odm::apm::Command,
    Arc<DocumentManager>,
    UnitOfWorkHandle,
    SchemaManagerHandle,
    MetadataFactoryHandle,
    FiltersHandle,
    ConfigurationHandle,
    Arc<ClassMetadata>,
    QueryBuilder,
    QueryHandle,
    Arc<DocumentPersister>,
    Arc<CollectionPersister>,
    Arc<PersistenceBuilder>,
    EventManagerHandle,
    Client,
    Database,
    Collection,
    Bucket,
    InsertOneResult,
    InsertManyResult,
    UpdateResult,
    DeleteResult,
    TypeHandle,
    FilterHandle,
    Event,
);

/// Calls a method of a wrapped object; `$this` is for fluent methods.
pub fn call(this: &Value, name: &str, arguments: &[Value]) -> Option<R> {
    any(this.object())?.call(this, name, arguments)
}

pub fn get(this: &Value, name: &str) -> Option<R> {
    any(this.object())?.get(name)
}

pub fn set(this: &Value, name: &str, value: &Value) -> Option<R<()>> {
    any(this.object())?.set(name, value)
}

/// The address of the Rust object that a wrapper holds.
pub fn address(object: &Object) -> Option<usize> {
    if let Some(repository) = object.downcast_ref::<RepositoryObject>() {
        return Some(Arc::as_ptr(&repository.0) as usize);
    }
    if let Some(generator) = object.downcast_ref::<GeneratorObject>() {
        return Some(Arc::as_ptr(&generator.0).cast::<()>() as usize);
    }
    any(object)?.address()
}

/// The properties for a comparison.
pub fn properties(object: &Object) -> PhpArray {
    object.properties()
}

/// The parents of the driver's and the library's exceptions.
pub fn exception_parents(class: &str) -> &'static [&'static str] {
    const RUNTIME: &str = "MongoDB\\Driver\\Exception\\RuntimeException";
    const SERVER: &str = "MongoDB\\Driver\\Exception\\ServerException";
    const DRIVER: &str = "MongoDB\\Driver\\Exception\\Exception";
    match class {
        "MongoDB\\Driver\\Exception\\BulkWriteException"
        | "MongoDB\\Driver\\Exception\\CommandException" => {
            &[SERVER, RUNTIME, DRIVER, "RuntimeException"]
        }
        SERVER | "MongoDB\\Driver\\Exception\\ConnectionException" => {
            &[RUNTIME, DRIVER, "RuntimeException"]
        }
        RUNTIME => &[DRIVER, "RuntimeException"],
        "MongoDB\\Driver\\Exception\\InvalidArgumentException"
        | "MongoDB\\Exception\\InvalidArgumentException" => &[
            DRIVER,
            "MongoDB\\Exception\\Exception",
            "InvalidArgumentException",
            "LogicException",
        ],
        "InvalidArgumentException" | "OutOfRangeException" | "BadMethodCallException" => {
            &["LogicException"]
        }
        "Symfony\\Component\\Uid\\Exception\\InvalidArgumentException" => {
            &["InvalidArgumentException", "LogicException"]
        }
        "UnexpectedValueException" | "OutOfBoundsException" => &["RuntimeException"],
        _ => &[],
    }
}

fn same_name(php: &str, rust: &str) -> bool {
    let mut rust = rust
        .trim_start_matches("r#")
        .bytes()
        .filter(|byte| *byte != b'_');
    php.bytes().all(|byte| {
        rust.next()
            .is_some_and(|other| byte.eq_ignore_ascii_case(&other))
    }) && rust.next().is_none()
}

/// Calls the Rust method whose name is the PHP method's, in snake case. The
/// numbers are the arguments that it takes.
macro_rules! methods {
    ($target:expr, $name:expr, $arguments:expr; $($method:ident($($index:literal),*))*) => {
        $(if same_name($name, stringify!($method)) {
            return Some((|| -> R {
                $target.$method($(argument($arguments, $index)?),*).into_php()
            })());
        })*
    };
}

/// Like [`methods!`], for methods that give the object itself.
macro_rules! fluent {
    ($this:expr, $target:expr, $name:expr, $arguments:expr; $($method:ident($($index:literal),*))*) => {
        $(if same_name($name, stringify!($method)) {
            return Some((|| -> R {
                $target.$method($(argument($arguments, $index)?),*);
                Ok($this.clone())
            })());
        })*
    };
}

/// [`fluent!`] for methods that take PHP values of any type.
macro_rules! fluent_values {
    ($this:expr, $target:expr, $name:expr, $arguments:expr; $($method:ident($($index:literal),*))*) => {
        $(if same_name($name, stringify!($method)) {
            $target.$method($(super::param($arguments, $index)),*);
            return Some(Ok($this.clone()));
        })*
    };
}

impl Native for Arc<DocumentManager> {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\DocumentManager".to_owned()
    }

    fn parents(&self) -> &'static [&'static str] {
        &["Doctrine\\Persistence\\ObjectManager"]
    }

    fn address(&self) -> Option<usize> {
        Some(Self::as_ptr(self) as usize)
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        methods!(self, name, a;
            get_client() get_class_metadata(0) get_document_database(0)
            get_document_databases() get_document_collection(0) get_document_bucket(0)
            get_document_collections() merge(0) lock(0, 1, 2) unlock(0) is_open() close()
            persist(0) remove(0) refresh(0) detach(0) contains(0)
            get_reference(0, 1) get_partial_reference(0, 1) create_reference(0, 1)
            get_class_name_for_association(0, 1) initialize_object(0)
            is_uninitialized_object(0)
        );
        if let Some(part) = super::library::manager_part(self, name) {
            return Some(part);
        }
        Some(match name.to_ascii_lowercase().as_str() {
            "getunitofwork" => UnitOfWorkHandle(Self::clone(self)).into_php(),
            "getschemamanager" => SchemaManagerHandle(Self::clone(self)).into_php(),
            "getmetadatafactory" => {
                MetadataFactoryHandle(self.get_metadata_factory().clone()).into_php()
            }
            "getfiltercollection" => FiltersHandle(Self::clone(self)).into_php(),
            "getconfiguration" => ConfigurationHandle::Of(Self::clone(self)).into_php(),
            "geteventmanager" => EventManagerHandle(self.get_event_manager()).into_php(),
            "getrepository" => argument(a, 0)
                .and_then(|name| self.get_repository(name))
                .map(repository),
            "createquerybuilder" => {
                query::Builder::new(self, names(&super::param(a, 0))).into_php()
            }
            "createaggregationbuilder" => argument(a, 0)
                .and_then(|name| self.create_aggregation_builder(name))
                .map(Into::into),
            "flush" => argument(a, 0)
                .and_then(|options| self.flush_with(options))
                .into_php(),
            "clear" => argument(a, 0)
                .and_then(|name| self.clear_class(name))
                .into_php(),
            "find" => match a.get(2) {
                None | Some(Value::Null) => argument(a, 0)
                    .and_then(|name| self.find(name, &super::param(a, 1)))
                    .into_php(),
                Some(mode) => argument(a, 0)
                    .and_then(|name| self.find_with_lock(name, &a[1], ops::to_int(mode), a.get(3)))
                    .into_php(),
            },
            _ => return None,
        })
    }
}

/// The PHP object of a repository.
pub fn repository(repository: Arc<DocumentRepository>) -> Value {
    Value::Object(Arc::new(RepositoryObject(repository)))
}

/// A class name, or a list of them.
fn names(value: &Value) -> query::DocumentNames {
    match value {
        Value::Null => None::<&str>.into(),
        Value::Array(names) => {
            let names: Vec<String> = names.values().map(text).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            names.as_slice().into()
        }
        name => text(name).as_str().into(),
    }
}

macro_rules! part_of_manager {
    ($($handle:ident: $type:ty, $method:ident, $class:literal;)*) => {
        $(
            /// A part of a document manager.
            #[derive(Debug, Clone)]
            pub struct $handle(pub Arc<DocumentManager>);

            impl std::ops::Deref for $handle {
                type Target = $type;

                fn deref(&self) -> &$type {
                    self.0.$method()
                }
            }
        )*
    };
}

part_of_manager! {
    UnitOfWorkHandle: UnitOfWork, get_unit_of_work, "";
    SchemaManagerHandle: SchemaManager, get_schema_manager, "";
    FiltersHandle: FilterCollection, get_filter_collection, "";
}

impl Native for UnitOfWorkHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\UnitOfWork".to_owned()
    }

    fn address(&self) -> Option<usize> {
        Some(std::ptr::from_ref::<UnitOfWork>(self) as usize)
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        methods!(self, name, a;
            get_document_persister(0) get_persistence_builder() get_collection_persister()
            commit(0) get_document_change_set(0) set_document_change_set(0, 1)
            get_document_actual_data(0) compute_change_set(0, 1) compute_change_sets()
            recompute_single_document_change_set(0, 1) schedule_for_insert(0, 1)
            schedule_for_upsert(0, 1) is_scheduled_for_insert(0) is_scheduled_for_upsert(0)
            schedule_for_update(0) is_scheduled_for_update(0)
            is_scheduled_for_synchronization(0) schedule_for_synchronization(0)
            schedule_for_delete(0, 1) is_scheduled_for_delete(0) is_document_scheduled(0)
            add_to_identity_map(0) get_document_state(0, 1) remove_from_identity_map(0)
            get_by_id(0, 1) is_in_identity_map(0) contains_id(0, 1)
            persist(0) remove(0) detach(0) refresh(0) clear(0)
            schedule_orphan_removal(0) unschedule_orphan_removal(0)
            schedule_collection_deletion(0) is_collection_scheduled_for_deletion(0)
            unschedule_collection_deletion(0) unschedule_collection_update(0)
            schedule_collection_update(0) is_collection_scheduled_for_update(0)
            get_visited_collections(0) get_scheduled_collections(0)
            has_scheduled_collections(0) load_collection(0) property_changed(0, 1, 2, 3)
            get_owning_document(0) get_or_create_document(0, 1, 2, 3)
            get_original_document_data(0) set_original_document_data(0, 1)
            set_original_document_property(0, 1, 2) get_document_identifier(0)
            has_pending_insertions() size() register_managed(0, 1, 2)
            get_scheduled_collection_deletions()
            get_scheduled_collection_updates() initialize_object(0) is_uninitialized_object(0)
            set_parent_association(0, 1, 2, 3)
        );
        // Its argument in PHP is the `spl_object_id()` of the document.
        if name == "clearDocumentChangeSet" {
            for document in self.get_scheduled_document_updates() {
                let id = super::functions::spl_object_id(args![document]).unwrap();
                if super::identical(&id, &a[0]) {
                    self.clear_document_change_set(&document);
                }
            }
            return Some(Ok(Value::Null));
        }
        // These arrays have `spl_object_id()` as their keys.
        let by_id = |objects: Vec<Object>| {
            Ok(Value::Array(
                objects
                    .into_iter()
                    .map(|object| {
                        let id = php2rs_compatibility_tools::value::value::spl_object_id(&object);
                        (Key::Int(id), Value::Object(object))
                    })
                    .collect(),
            ))
        };
        Some(match name.to_ascii_lowercase().as_str() {
            "getscheduleddocumentinsertions" => by_id(self.get_scheduled_document_insertions()),
            "getscheduleddocumentupserts" => by_id(self.get_scheduled_document_upserts()),
            "getscheduleddocumentupdates" => by_id(self.get_scheduled_document_updates()),
            "getscheduleddocumentdeletions" => by_id(self.get_scheduled_document_deletions()),
            "getidentitymap" => by_name(self.get_identity_map()),
            "trygetbyid" => (|| {
                let class: &ClassMetadata = argument(a, 1)?;
                Ok(self
                    .try_get_by_id(&a[0], class)?
                    .map_or(Value::Bool(false), Value::Object))
            })(),
            "getparentassociation" => (|| {
                Ok(self
                    .get_parent_association(argument(a, 0)?)
                    .map_or(Value::Null, |(mapping, parent, path)| {
                        args![mapping, parent, path].to_vec().to_value()
                    }))
            })(),
            _ => return None,
        })
    }
}

impl Native for SchemaManagerHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\SchemaManager".to_owned()
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        super::natives::schema_manager(self, name, a)
    }
}

/// `$dm->getMetadataFactory()`.
#[derive(Debug, Clone)]
pub struct MetadataFactoryHandle(pub Arc<ClassMetadataFactory>);

impl Native for MetadataFactoryHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactory".to_owned()
    }

    fn parents(&self) -> &'static [&'static str] {
        &["Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactoryInterface"]
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        use php2rs_doctrine_persistence::mapping::ClassMetadataFactory as _;
        let factory = &self.0;
        Some(match name.to_ascii_lowercase().as_str() {
            "getmetadatafor" => argument(a, 0)
                .and_then(|name| factory.get_metadata_for(name))
                .into_php(),
            "getallmetadata" => factory.get_all_metadata().into_php(),
            "hasmetadatafor" => argument(a, 0)
                .map(|name| factory.has_metadata_for(name))
                .into_php(),
            "istransient" => argument(a, 0)
                .and_then(|name| factory.is_transient(name))
                .into_php(),
            "setdocumentmanager" => {
                let dm = native::<Arc<DocumentManager>>(&a[0]).unwrap();
                factory.set_document_manager(Arc::downgrade(dm));
                Ok(Value::Null)
            }
            // The factory reads it from the document manager.
            "setconfiguration" => Ok(Value::Null),
            "setmetadatafor" => (|| {
                factory.set_metadata_for(argument(a, 0)?, argument(a, 1)?)?;
                Ok(Value::Null)
            })(),
            _ => return None,
        })
    }
}

impl Native for FiltersHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Query\\FilterCollection".to_owned()
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        methods!(self, name, a; has(0) is_enabled(0) get_filter_criteria(0));
        let wrap = |filter: R<Arc<dyn BsonFilter>>| filter.map(FilterHandle).into_php();
        Some(match name.to_ascii_lowercase().as_str() {
            "enable" => wrap(argument(a, 0).and_then(|name| self.enable(name))),
            "disable" => wrap(argument(a, 0).and_then(|name| self.disable(name))),
            "getfilter" => wrap(argument(a, 0).and_then(|name| self.get_filter(name))),
            "getenabledfilters" => by_name(
                self.get_enabled_filters()
                    .into_iter()
                    .map(|(name, filter)| (name, FilterHandle(filter))),
            ),
            _ => return None,
        })
    }
}

/// A filter.
#[derive(Debug, Clone)]
pub struct FilterHandle(pub Arc<dyn BsonFilter>);

impl Native for FilterHandle {
    fn class_name(&self) -> String {
        self.0.class().to_owned()
    }

    fn parents(&self) -> &'static [&'static str] {
        &["Doctrine\\ODM\\MongoDB\\Query\\Filter\\BsonFilter"]
    }

    fn address(&self) -> Option<usize> {
        Some(Arc::as_ptr(&self.0).cast::<()>() as usize)
    }

    fn call(&self, this: &Value, name: &str, a: &[Value]) -> Option<R> {
        Some(match name.to_ascii_lowercase().as_str() {
            "setparameter" => {
                self.0
                    .parameters()
                    .set_parameter(&text(&a[0]), a[1].clone());
                Ok(this.clone())
            }
            "getparameter" => self.0.parameters().get_parameter(&text(&a[0])),
            "addfiltercriteria" => argument(a, 0)
                .and_then(|class| self.0.add_filter_criteria(class))
                .into_php(),
            _ => return None,
        })
    }
}

/// A configuration, or the one of a document manager.
#[derive(Debug, Clone)]
pub enum ConfigurationHandle {
    New(Arc<Mutex<Configuration>>),
    Of(Arc<DocumentManager>),
}

impl ConfigurationHandle {
    pub fn new(configuration: Configuration) -> Self {
        Self::New(Arc::new(Mutex::new(configuration)))
    }

    /// Reads the configuration.
    pub fn read<T>(&self, read: impl FnOnce(&Configuration) -> T) -> T {
        match self {
            Self::New(configuration) => read(&configuration.lock().unwrap()),
            Self::Of(dm) => read(&dm.get_configuration()),
        }
    }

    /// Changes the configuration.
    pub fn write<T>(&self, write: impl FnOnce(&mut Configuration) -> T) -> T {
        match self {
            Self::New(configuration) => write(&mut configuration.lock().unwrap()),
            Self::Of(dm) => dm.update_configuration(write),
        }
    }
}

impl Native for ConfigurationHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Configuration".to_owned()
    }

    fn address(&self) -> Option<usize> {
        Some(match self {
            Self::New(configuration) => Arc::as_ptr(configuration) as usize,
            Self::Of(dm) => Arc::as_ptr(dm) as usize + 1,
        })
    }

    fn call(&self, this: &Value, name: &str, a: &[Value]) -> Option<R> {
        super::natives::configuration(self, this, name, a)
    }
}

impl Native for Arc<ClassMetadata> {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata".to_owned()
    }

    fn parents(&self) -> &'static [&'static str] {
        &["Doctrine\\Persistence\\Mapping\\ClassMetadata"]
    }

    fn address(&self) -> Option<usize> {
        Some(Self::as_ptr(self) as usize)
    }

    fn properties(&self) -> PhpArray {
        self.read().properties()
    }

    fn get(&self, name: &str) -> Option<R> {
        if name == "reflClass" {
            return Some(Ok(super::library::reflection_class(self.name())));
        }
        if name == "reflFields" {
            return Some(super::bases::ReflectionFieldsHandle(self.clone()).into_php());
        }
        if name == "propertyAccessors" {
            let accessors = self.read().property_accessors.clone();
            return Some(by_name(accessors.into_iter().map(|(name, accessor)| {
                (name, super::bases::AccessorHandle(accessor))
            })));
        }
        self.read().property(name).map(Ok)
    }

    fn set(&self, name: &str, value: &Value) -> Option<R<()>> {
        match self.write().set_property(name, value) {
            Ok(false) => None,
            Ok(true) => Some(Ok(())),
            Err(thrown) => Some(Err(thrown)),
        }
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        if name == "getPropertyAccessors" {
            return self.get("propertyAccessors");
        }
        if name == "getReflectionClass" {
            return Some(Ok(super::library::reflection_class(self.name())));
        }
        methods!(self, name, a;
            get_field_mapping(0) get_field_mappings()
            get_identifier_value(0) get_identifier_object(0) set_identifier_value(0, 1)
            get_field_value(0, 1) set_field_value(0, 1, 2)
            get_php_identifier_value(0) get_database_identifier_value(0) new_instance()
        );
        match name {
            "getReflectionProperties" => {
                return Some(super::bases::ReflectionFieldsHandle(self.clone()).into_php());
            }
            "getReflectionProperty" => {
                return Some(
                    self.get_reflection_property(&text(&a[0]))
                        .map(super::bases::AccessorHandle)
                        .into_php(),
                );
            }
            "invokeLifecycleCallbacks" => {
                return Some(
                    argument(a, 1)
                        .and_then(|document| {
                            self.invoke_lifecycle_callbacks(&text(&a[0]), document, None)
                        })
                        .into_php(),
                );
            }
            _ => {}
        }
        if let Some(answer) = metadata_interface(self, name, a) {
            return Some(answer);
        }
        if let Some(answer) = metadata_read(&self.read(), name, a) {
            return Some(answer);
        }
        metadata_write(&mut self.write(), name, a)
    }
}

fn metadata_interface(metadata: &ClassMetadata, name: &str, a: &[Value]) -> Option<R> {
    use PersistenceClassMetadata as _;
    methods!(metadata, name, a;
        get_name() get_identifier() is_identifier(0) has_field(0) has_association(0)
        is_single_valued_association(0) is_collection_valued_association(0)
        get_field_names() get_identifier_field_names() get_association_names()
        get_type_of_field(0) get_association_target_class(0)
        is_association_inverse_side(0) get_association_mapped_by_target_field(0)
        get_identifier_values(0)
    );
    None
}

fn metadata_read(info: &ClassMetadataInfo, name: &str, a: &[Value]) -> Option<R> {
    methods!(info, name, a;
        get_field_mapping_by_db_field_name(0) get_identifier_mapping()
        get_lifecycle_callbacks(0) has_lifecycle_callbacks(0)
        get_embedded_fields_mappings() get_association_collection_class(0)
        has_discriminator() is_inherited_field(0) is_inheritance_type_single_collection()
        is_document() is_mapped_to_collection() is_id_generator_increment()
        is_change_tracking_deferred_explicit() is_change_tracking_notify() is_sharded()
        get_bucket_name() get_chunk_size_bytes() is_change_tracking_deferred_implicit()
        is_single_valued_reference(0) is_collection_valued_reference(0)
        is_single_valued_embed(0) is_collection_valued_embed(0)
        has_reference(0) has_embed(0) is_nullable(0)
        is_inheritance_type_none() is_inheritance_type_collection_per_class()
        get_indexes() has_indexes() get_search_indexes() has_search_indexes()
        get_shard_key() get_validator() get_validation_action() get_validation_level()
        get_write_concern() has_write_concern() get_collection_capped()
        get_collection_size() get_collection_max() is_id_generator_auto()
        is_id_generator_uuid() is_id_generator_none() get_root_class() is_view()
    );
    Some(match name.to_ascii_lowercase().as_str() {
        "getcollection" => info.collection.as_str().into_php(),
        "getdatabase" => info.db.clone().into_php(),
        "__serialize" => info.serialize().into_php(),
        "__sleep" => info.serialized_properties().into_php(),
        _ => return None,
    })
}

fn metadata_write(info: &mut ClassMetadataInfo, name: &str, a: &[Value]) -> Option<R> {
    methods!(info, name, a;
        set_collection(0) set_custom_repository_class(0) add_lifecycle_callback(0, 1)
        set_discriminator_field(0) set_discriminator_map(0) set_discriminator_value(0)
        set_default_discriminator_value(0) add_index(0, 1) set_shard_key(0, 1)
        set_bucket_name(0) mark_view_of(0)
        map_one_embedded(0) map_many_embedded(0) map_one_reference(0) map_many_reference(0)
        map_field(0) set_version_mapping(0) set_lock_mapping(0)
        add_inherited_field_mapping(0) add_inherited_association_mapping(0)
        set_identifier(0) set_inheritance_type(0) set_lifecycle_callbacks(0)
        set_also_load_methods(0) set_validator(0) set_validation_action(0)
        set_validation_level(0) set_read_preference(0, 1) set_write_concern(0)
        set_change_tracking_policy(0) set_database(0) set_chunk_size_bytes(0)
        set_collection_capped(0) set_collection_size(0) set_collection_max(0)
        set_id_generator_type(0) set_id_generator_options(0) set_versioned(0)
        set_version_field(0) set_lockable(0) set_lock_field(0) mark_read_only()
    );
    Some(match name.to_ascii_lowercase().as_str() {
        "setsubclasses" => argument::<Vec<String>>(a, 0).map(|classes| {
            info.set_subclasses(&classes);
            Value::Null
        }),
        "setparentclasses" => argument::<Vec<String>>(a, 0).map(|classes| {
            info.set_parent_classes(&classes);
            Value::Null
        }),
        "registeralsoloadmethod" => {
            let fields = match &a[1] {
                Value::Array(fields) => fields.values().map(text).collect(),
                field => vec![text(field)],
            };
            info.register_also_load_method(&text(&a[0]), fields);
            Ok(Value::Null)
        }
        "addsearchindex" => (|| {
            let kind = a.get(2).map_or_else(|| "search".to_owned(), text);
            info.add_search_index(argument(a, 0)?, argument(a, 1)?, &kind)
                .into_php()
        })(),
        "markastimeseries" => {
            match info.set_property("timeSeriesOptions", &a[0]) {
                Ok(_) => {}
                Err(thrown) => return Some(Err(thrown)),
            }
            let options = info.time_series_options.take().unwrap();
            info.mark_as_time_series(options).into_php()
        }
        "setidgenerator" if native::<super::library::GeneratorHandle>(&a[0]).is_some() => {
            let generator = native::<super::library::GeneratorHandle>(&a[0]).unwrap();
            let generator = GeneratorObject(generator.generator().unwrap());
            info.set_property("idGenerator", &Value::new_object(generator))
                .map(|_| Value::Null)
        }
        "setidgenerator" => info.set_property("idGenerator", &a[0]).map(|_| Value::Null),
        _ => return None,
    })
}

/// A query builder.
#[derive(Debug)]
pub struct QueryBuilder(pub Mutex<query::Builder>);

impl IntoPhp for query::Builder {
    fn into_php(self) -> R {
        QueryBuilder(Mutex::new(self)).into_php()
    }
}

impl Native for QueryBuilder {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Query\\Builder".to_owned()
    }

    fn call(&self, this: &Value, name: &str, a: &[Value]) -> Option<R> {
        super::natives::query_builder(&mut self.0.lock().unwrap(), this, name, a)
    }
}

/// A query.
#[derive(Debug)]
pub struct QueryHandle(pub Mutex<query::Query>);

impl IntoPhp for query::Query {
    fn into_php(self) -> R {
        QueryHandle(Mutex::new(self)).into_php()
    }
}

impl IntoPhp for QueryResult {
    fn into_php(self) -> R {
        match self {
            Self::Insert(result) => result.into_php(),
            Self::Update(result) => result.into_php(),
            Self::Delete(result) => result.into_php(),
            Self::Iterator(iterator) => iterator.into_php(),
            other => Ok(other.into_value()),
        }
    }
}

impl Native for QueryHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Query\\Query".to_owned()
    }

    fn parents(&self) -> &'static [&'static str] {
        &[
            "Doctrine\\ODM\\MongoDB\\Iterator\\IterableResult",
            "IteratorAggregate",
        ]
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        let mut query = self.0.lock().unwrap();
        methods!(query, name, a;
            get_query() get_class() get_document_manager() set_hydrate(0) set_read_only(0)
            set_refresh(0) set_rewindable(0) execute() to_array() get_single_result()
        );
        Some(match name.to_ascii_lowercase().as_str() {
            "gettype" => Ok(Value::Int(query.get_type().number())),
            "debug" => match a.first() {
                Some(part) => Ok(query.debug_part(&text(part))),
                None => Ok(Value::Array(query.get_query().clone())),
            },
            "getiterator" => query.get_iterator_object(),
            _ => return None,
        })
    }

    fn pairs(&self) -> Option<R<Vec<(Value, Value)>>> {
        let mut query = self.0.lock().unwrap();
        Some((|| {
            let iterator = query.get_iterator()?;
            let mut pairs = Vec::new();
            iterator.rewind()?;
            while iterator.valid()? {
                let value = iterator.current()?;
                pairs.push((iterator.key()?, value));
                iterator.next()?;
            }
            Ok(pairs)
        })())
    }
}

impl IntoPhp for CachingIterator {
    fn into_php(self) -> R {
        Ok(ResultIteratorObject::value(Box::new(self)))
    }
}

impl IntoPhp for Box<dyn ResultIterator> {
    fn into_php(self) -> R {
        Ok(ResultIteratorObject::value(self))
    }
}

impl Native for Arc<DocumentPersister> {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Persisters\\DocumentPersister".to_owned()
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        methods!(self, name, a;
            get_class_metadata() update(0, 1) delete(0, 1) refresh(0) exists(0)
            lock(0, 1) unlock(0) load(0, 1, 2, 4) load_all(0, 1, 2, 3) load_collection(0)
            create_reference_many_inverse_side_query(0)
            create_reference_many_with_repository_method_cursor(0)
            prepare_sort(0) prepare_projection(0) add_filter_to_prepared_query(0)
            prepare_field_name(0) add_discriminator_to_prepared_query(0)
            prepare_query_or_new_obj(0, 1) get_shard_key_query(0)
        );
        Some(match name.to_ascii_lowercase().as_str() {
            "executeinserts" => argument::<Vec<Object>>(a, 0)
                .and_then(|documents| self.execute_inserts(&documents, argument(a, 1)?))
                .into_php(),
            "executeupserts" => argument::<Vec<Object>>(a, 0)
                .and_then(|documents| self.execute_upserts(&documents, argument(a, 1)?))
                .into_php(),
            _ => return None,
        })
    }
}

macro_rules! shared {
    ($($type:ty),*) => {
        $(impl IntoPhp for $type {
            fn into_php(self) -> R {
                Arc::new(self).into_php()
            }
        })*
    };
}

shared!(CollectionPersister, PersistenceBuilder);

impl Native for Arc<CollectionPersister> {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Persisters\\CollectionPersister".to_owned()
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        Some(match name {
            "delete" => argument::<Vec<Object>>(a, 1)
                .and_then(|all| self.delete(argument(a, 0)?, &all, argument(a, 2)?))
                .into_php(),
            "update" => argument::<Vec<Object>>(a, 1)
                .and_then(|all| self.update(argument(a, 0)?, &all, argument(a, 2)?))
                .into_php(),
            _ => return None,
        })
    }
}

impl Native for Arc<PersistenceBuilder> {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Persisters\\PersistenceBuilder".to_owned()
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        methods!(self, name, a;
            prepare_insert_data(0) prepare_update_data(0) prepare_upsert_data(0)
            prepare_referenced_document_value(0, 1) prepare_embedded_document_value(0, 1, 2)
            prepare_associated_document_value(0, 1, 2)
            prepare_associated_collection_value(0, 1)
        );
        None
    }
}

/// An event manager.
#[derive(Clone)]
pub struct EventManagerHandle(pub Arc<dyn EventManagerInterface>);

impl fmt::Debug for EventManagerHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EventManager")
    }
}

/// A PHP object that listens to events.
#[derive(Debug)]
struct Listener(Value);

impl EventListener for Listener {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        let event = event_object(event_args);
        match &self.0 {
            closure if closure.is("Closure") => closure.invoke(&[event]),
            object => object.call(event_name, &[event]),
        }
        .map(|_| ())
        .map_err(Into::into)
    }
}

impl EventSubscriber for Listener {
    fn get_subscribed_events(&self) -> Vec<String> {
        let events = self.0.call("getSubscribedEvents", &[]).unwrap();
        events
            .each()
            .unwrap()
            .iter()
            .map(|(_, event)| text(event))
            .collect()
    }
}

impl Native for EventManagerHandle {
    fn class_name(&self) -> String {
        "Doctrine\\Common\\EventManager".to_owned()
    }

    fn address(&self) -> Option<usize> {
        Some(Arc::as_ptr(&self.0).cast::<()>() as usize)
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        Some(match name.to_ascii_lowercase().as_str() {
            "addeventlistener" => {
                let events: Vec<String> = match &a[0] {
                    Value::Array(events) => events.values().map(text).collect(),
                    event => vec![text(event)],
                };
                let events: Vec<&str> = events.iter().map(String::as_str).collect();
                self.0
                    .add_event_listener(&events, Arc::new(Listener(a[1].clone())));
                Ok(Value::Null)
            }
            "addeventsubscriber" => {
                self.0
                    .add_event_subscriber(Arc::new(Listener(a[0].clone())));
                Ok(Value::Null)
            }
            "haslisteners" => Ok(Value::Bool(self.0.has_listeners(&text(&a[0])))),
            _ => return None,
        })
    }
}

/// The arguments of an event.
#[derive(Clone)]
pub enum Event {
    Lifecycle(event::LifecycleEventArgs),
    PreUpdate(event::PreUpdateEventArgs),
    PreLoad(event::PreLoadEventArgs),
    Manager(event::ManagerEventArgs),
    PostCollectionLoad(event::PostCollectionLoadEventArgs),
    OnClear(event::OnClearEventArgs),
    LoadClassMetadata(event::LoadClassMetadataEventArgs),
    DocumentNotFound(event::DocumentNotFoundEventArgs),
    OnClassMetadataNotFound(event::OnClassMetadataNotFoundEventArgs),
    Other,
}

impl fmt::Debug for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.class_name())
    }
}

/// The PHP object of the arguments of an event.
pub fn event_object(arguments: &dyn EventArgs) -> Value {
    let any: &dyn std::any::Any = arguments;
    macro_rules! event {
        ($($variant:ident: $type:ident),*) => {
            $(if let Some(arguments) = any.downcast_ref::<event::$type>() {
                return wrap(Event::$variant(arguments.clone()));
            })*
        };
    }
    event!(
        Lifecycle: LifecycleEventArgs,
        PreUpdate: PreUpdateEventArgs,
        PreLoad: PreLoadEventArgs,
        Manager: ManagerEventArgs,
        PostCollectionLoad: PostCollectionLoadEventArgs,
        OnClear: OnClearEventArgs,
        LoadClassMetadata: LoadClassMetadataEventArgs,
        DocumentNotFound: DocumentNotFoundEventArgs,
        OnClassMetadataNotFound: OnClassMetadataNotFoundEventArgs
    );
    wrap(Event::Other)
}

impl Event {
    fn lifecycle(&self) -> Option<&event::LifecycleEventArgs> {
        match self {
            Self::Lifecycle(event) => Some(event),
            Self::PreUpdate(event) => Some(event.lifecycle()),
            Self::PreLoad(event) => Some(event.lifecycle()),
            Self::DocumentNotFound(event) => Some(event.lifecycle()),
            _ => None,
        }
    }
}

impl Native for Event {
    fn class_name(&self) -> String {
        let name = match self {
            Self::Lifecycle(_) => "LifecycleEventArgs",
            Self::PreUpdate(_) => "PreUpdateEventArgs",
            Self::PreLoad(_) => "PreLoadEventArgs",
            Self::Manager(_) => "ManagerEventArgs",
            Self::PostCollectionLoad(_) => "PostCollectionLoadEventArgs",
            Self::OnClear(_) => "OnClearEventArgs",
            Self::LoadClassMetadata(_) => "LoadClassMetadataEventArgs",
            Self::DocumentNotFound(_) => "DocumentNotFoundEventArgs",
            Self::OnClassMetadataNotFound(_) => "OnClassMetadataNotFoundEventArgs",
            Self::Other => return "Doctrine\\Common\\EventArgs".to_owned(),
        };
        format!("Doctrine\\ODM\\MongoDB\\Event\\{name}")
    }

    fn parents(&self) -> &'static [&'static str] {
        &["Doctrine\\Common\\EventArgs"]
    }

    fn get(&self, name: &str) -> Option<R> {
        (name == "session").then(|| {
            Ok(self
                .lifecycle()
                .and_then(|event| event.session())
                .map_or(Value::Null, |session| Value::new_object(session.clone())))
        })
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        match self {
            Self::PreUpdate(event) => {
                methods!(event, name, a;
                    get_document_change_set() has_changed_field(0) get_old_value(0)
                    get_new_value(0) set_new_value(0, 1)
                );
            }
            Self::PreLoad(event) => {
                if name == "getData" {
                    return Some(Ok(Value::Array(event.get_data())));
                }
                if name == "setData" {
                    return Some(argument(a, 0).map(|data| event.set_data(data)).into_php());
                }
            }
            Self::Manager(event) => methods!(event, name, a; get_document_manager()),
            Self::PostCollectionLoad(event) => {
                methods!(event, name, a; get_document_manager());
                if name == "getCollection" {
                    return Some(Ok(event.get_collection_object().to_value()));
                }
            }
            Self::OnClear(event) => {
                methods!(event, name, a;
                    get_document_manager() get_document_class() clears_all_documents()
                );
            }
            Self::LoadClassMetadata(event) => {
                methods!(event, name, a; get_document_manager() get_class_metadata());
            }
            Self::DocumentNotFound(event) => {
                methods!(event, name, a;
                    get_identifier() is_exception_disabled()
                );
                if name == "disableException" {
                    let disable = a.first().is_none_or(Value::is_truthy);
                    return Some({
                        let _: () = event.disable_exception(disable);
                        ().into_php()
                    });
                }
            }
            Self::OnClassMetadataNotFound(event) => {
                methods!(event, name, a;
                    get_class_name() get_document_manager() get_found_metadata()
                    set_found_metadata(0)
                );
                if name == "getObjectManager" {
                    return Some(event.get_document_manager().into_php());
                }
            }
            Self::Lifecycle(_) | Self::Other => {}
        }
        let event = self.lifecycle()?;
        methods!(event, name, a;
            get_document() get_object() get_document_manager() is_in_transaction()
        );
        (name == "getObjectManager").then(|| event.get_document_manager().into_php())
    }
}

/// A field type.
#[derive(Debug, Clone)]
pub struct TypeHandle(pub TypeRef);

impl Native for TypeHandle {
    fn class_name(&self) -> String {
        self.0.class().to_owned()
    }

    fn parents(&self) -> &'static [&'static str] {
        const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
        const VERSIONABLE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Versionable";
        const INCREMENTABLE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Incrementable";
        let class = self.0.class();
        match class.rsplit('\\').next().unwrap() {
            "IntType" | "Int64Type" | "Decimal128Type" => &[TYPE, VERSIONABLE, INCREMENTABLE],
            "DateType" | "DateImmutableType" | "ObjectIdType" => &[TYPE, VERSIONABLE],
            "FloatType" => &[TYPE, INCREMENTABLE],
            _ => &[TYPE],
        }
    }

    fn address(&self) -> Option<usize> {
        Some(Arc::as_ptr(&self.0).cast::<()>() as usize)
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        let null = Value::Null;
        let (first, second) = (a.first().unwrap_or(&null), a.get(1).unwrap_or(&null));
        Some(match name {
            "convertToDatabaseValue" => self.0.convert_to_database_value(first),
            "convertToPHPValue" => self.0.convert_to_php_value(first),
            "getDateTime" => return super::library::get_date_time(self.0.class(), first),
            "getNextVersion" => return self.0.next_version(first),
            "diff" => return self.0.diff(first, second),
            _ => return None,
        })
    }
}

/// `options` with the values of a `Client`, a `Database`, ...
macro_rules! library {
    ($($type:ident, $class:literal; $($method:ident($($index:literal),*))*;)*) => {
        $(impl Native for $type {
            fn class_name(&self) -> String {
                $class.to_owned()
            }

            fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
                let name = library_name(name);
                let empty = args![PhpArray::new()];
                let reads = ["count", "countDocuments", "find", "findOne"].contains(&name);
                let a = if a.is_empty() && reads { empty } else { a };
                methods!(self.clone(), name, a; $($method($($index),*))*);
                super::natives::library(self, name, a)
            }
        })*
    };
}

/// The getters of the library have no `get` in Rust.
fn library_name(name: &str) -> &str {
    match name {
        "getCollectionName"
        | "getDatabaseName"
        | "getNamespace"
        | "getWriteConcern"
        | "getReadPreference"
        | "getReadConcern"
        | "getTypeMap"
        | "getManager"
        | "getInsertedId"
        | "getInsertedCount"
        | "getInsertedIds"
        | "getMatchedCount"
        | "getModifiedCount"
        | "getUpsertedCount"
        | "getUpsertedId"
        | "getDeletedCount"
        | "getBucketName"
        | "getChunksCollection"
        | "getFilesCollection"
        | "getChunkSizeBytes" => &name[3..],
        _ => name,
    }
}

library! {
    Client, "MongoDB\\Client";
        drop_database(0, 1) get_collection(0, 1, 2) get_database(0, 1)
        select_collection(0, 1, 2) select_database(0, 1) read_preference() read_concern()
        write_concern() type_map() manager() list_database_names(0) list_databases(0)
        start_session(0);
    Database, "MongoDB\\Database";
        command(0, 1) create_collection(0, 1) drop(0) drop_collection(0, 1)
        get_collection(0, 1) select_collection(0, 1) get_grid_fs_bucket(0)
        select_grid_fs_bucket(0) database_name() read_preference() read_concern()
        write_concern() type_map() list_collection_names(0) list_collections(0)
        modify_collection(0, 1, 2);
    Collection, "MongoDB\\Collection";
        count(0, 1) count_documents(0, 1) create_index(0, 1)
        create_indexes(0, 1) delete_many(0, 1) delete_one(0, 1) distinct(0, 1, 2) drop(0)
        drop_index(0, 1) drop_indexes(0) estimated_document_count(0) find(0, 1)
        find_one(0, 1) find_one_and_delete(0, 1) find_one_and_replace(0, 1, 2)
        find_one_and_update(0, 1, 2) collection_name() database_name() namespace()
        read_preference() read_concern() write_concern() type_map() insert_many(0, 1)
        insert_one(0, 1) list_indexes(0) list_search_indexes(0) replace_one(0, 1, 2)
        update_many(0, 1, 2) update_one(0, 1, 2);
    Bucket, "MongoDB\\GridFS\\Bucket";
        delete(0) drop() find(0, 1) find_one(0, 1) bucket_name() chunks_collection()
        chunk_size_bytes() database_name() files_collection() rename(0, 1)
        file_document_for_stream(0) file_id_for_stream(0) read_preference()
        read_concern() write_concern() type_map() open_download_stream(0)
        open_upload_stream(0, 1) upload_from_stream(0, 1, 2);
    InsertOneResult, "MongoDB\\InsertOneResult";
        inserted_count() inserted_id() is_acknowledged();
    InsertManyResult, "MongoDB\\InsertManyResult";
        inserted_count() inserted_ids() is_acknowledged();
    UpdateResult, "MongoDB\\UpdateResult";
        matched_count() modified_count() upserted_count() upserted_id() is_acknowledged();
    DeleteResult, "MongoDB\\DeleteResult";
        deleted_count() is_acknowledged();
}

macro_rules! into_object {
    ($($type:ty),*) => {
        $(impl IntoPhp for $type {
            fn into_php(self) -> R {
                Ok(self.object())
            }
        })*
    };
}

into_object!(IndexInfo, CollectionInfo, DatabaseInfo);

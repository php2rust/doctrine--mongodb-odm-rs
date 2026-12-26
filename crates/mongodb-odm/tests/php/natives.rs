//! What PHP and its extensions declare: the constructors, the static methods
//! and the methods that the Rust objects do not have by name.
//!
//! Upstream: none

use std::any::Any;
use std::sync::Arc;

use php2rs_compatibility_tools::value::datetime::{
    DateTime, DateTimeImmutable, TimeZone, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::object::{ArrayIterator, Closure, StdClass};
use php2rs_compatibility_tools::value::spl::SplObjectStorage;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, date_create, ops};
use php2rs_doctrine_collections::object::ArrayCollectionObject;
use php2rs_doctrine_mongodb_odm::id::GeneratorObject;
use php2rs_doctrine_mongodb_odm::iterator::{CachingIterator, UnrewindableIterator};
use php2rs_doctrine_mongodb_odm::mapping::class_metadata::ClassMetadata;
use php2rs_doctrine_mongodb_odm::persistent_collection::PersistentCollection;
use php2rs_doctrine_mongodb_odm::query::{self, Primer};
use php2rs_doctrine_mongodb_odm::repository::RepositoryObject;
use php2rs_doctrine_mongodb_odm::schema_manager::SchemaManager;
use php2rs_doctrine_mongodb_odm::{Configuration, DocumentManager, DocumentRepository, types};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::{
    ReadConcern, ReadPreference, WriteConcern,
};
use php2rs_mongodb_mongodb::{Client, Collection};
use symfony_uid::value::{Uid, UidValue};
use symfony_uid::{Uuid, UuidClass};

use super::library::PartHandle;
use super::objects::{
    self, ConfigurationHandle, EventManagerHandle, FromArgument, IntoPhp, SchemaManagerHandle,
    TypeHandle, argument, native, wrap,
};
use super::{Php, R, ToValue, args, classes, error, exceptions, param, text};

/// `new $class(...$arguments)`.
pub fn new(class: &str, a: &[Value]) -> R {
    if let Some(object) = new_native(class.trim_start_matches('\\'), a) {
        return object;
    }
    let class = class.trim_start_matches('\\');
    let internal = !class.contains('\\') && class.ends_with("Exception");
    if !internal && let Some(object) = classes::new_declared(class, a) {
        return object;
    }
    if class.ends_with("Exception") || class.ends_with("Error") {
        let mut thrown = Thrown::new(
            class,
            a.first().map(text).unwrap_or_default(),
            a.get(1).map(ops::to_int).unwrap_or_default(),
        );
        if let Some(Value::Object(previous)) = a.get(2) {
            thrown.previous = Some(Box::new(
                exceptions::throw::<()>(Value::Object(previous.clone())).unwrap_err(),
            ));
        }
        return Ok(Value::new_object(exceptions::Exception(thrown)));
    }
    error(format!("Class \"{class}\" not found"))
}

fn bytes(value: &Value) -> Vec<u8> {
    ops::to_string(value).unwrap().as_bytes().to_vec()
}

fn zone(value: Option<&Value>) -> Option<TimeZone> {
    let zone = value.filter(|zone| !zone.is_null())?;
    TimeZone::identifier(&text(&zone.get("name").ok()?))
}

/// `new DateTime($text, $timezone)`.
fn date(a: &[Value]) -> R<DateTimeImmutable> {
    if let Some(timestamp) = a.first().map(text).and_then(|text| {
        let timestamp = text.strip_prefix('@')?;
        timestamp.parse::<i64>().ok()
    }) {
        return Ok(DateTimeImmutable::from_timestamp(
            timestamp,
            0,
            TimeZone::identifier("UTC").unwrap(),
        ));
    }
    let text = a.first().map(bytes).unwrap_or_else(|| b"now".to_vec());
    match date_create::date_create(&text, zone(a.get(1))) {
        Ok(Ok(date)) => Ok(date),
        other => panic!(
            "new DateTime({:?}): {other:?}",
            String::from_utf8_lossy(&text)
        ),
    }
}

fn new_native(class: &str, a: &[Value]) -> Option<R> {
    if let Some(object) = super::bases::new(class, a) {
        return Some(object);
    }
    if let Some(object) = super::library::new(class, a) {
        return Some(object);
    }
    let odm = class.strip_prefix("Doctrine\\ODM\\MongoDB\\");
    if let Some(class) = odm {
        return new_odm(class, a);
    }
    Some(match class {
        "stdClass" => Ok(StdClass::object(PhpArray::new())),
        "SplObjectStorage" => Ok(Value::new_object(SplObjectStorage::new())),
        "DateTime" => date(a).map(DateTime::object),
        "DateTimeImmutable" => date(a).map(DateTimeImmutable::object),
        "DateTimeZone" => Ok(super::library::zone(a[0].clone())),
        "Doctrine\\Common\\Collections\\ArrayCollection" => {
            argument(a, 0).map(ArrayCollectionObject::value)
        }
        "Doctrine\\Common\\EventManager" => {
            EventManagerHandle(Arc::new(php2rs_doctrine_event_manager::EventManager::new()))
                .into_php()
        }
        "MongoDB\\Client" => {
            let uri = argument(a, 0);
            uri.and_then(|uri| Client::new(uri, argument(a, 1)?, argument(a, 2)?))
                .into_php()
        }
        "MongoDB\\BSON\\ObjectId" => match a.first() {
            None | Some(Value::Null) => Ok(bson::ObjectId::generate().object()),
            Some(id) => bson::ObjectId::parse(&bytes(id)).map(bson::ObjectId::object),
        },
        "MongoDB\\BSON\\UTCDateTime" => {
            bson::UtcDateTime::new(&param(a, 0)).map(bson::UtcDateTime::object)
        }
        "MongoDB\\BSON\\Binary" => {
            bson::Binary::new(bytes(&a[0]), a.get(1).map(ops::to_int).unwrap_or_default())
                .map(bson::Binary::object)
        }
        "MongoDB\\BSON\\Decimal128" => {
            bson::Decimal128::new(&bytes(&a[0])).map(bson::Decimal128::object)
        }
        "MongoDB\\BSON\\MinKey" => Ok(bson::MinKey.object()),
        "MongoDB\\BSON\\MaxKey" => Ok(bson::MaxKey.object()),
        "PHPUnit\\Framework\\Constraint\\IsInstanceOf" => {
            Ok(super::assertions::constraint("isInstanceOf", a))
        }
        "Symfony\\Component\\Uid\\UuidV4" => Ok(match a.first() {
            None => UidValue::value(Uid::Uuid(Uuid::new_of(UuidClass::V4, None).unwrap())),
            Some(uuid) => UidValue::value(Uid::Uuid(Uuid::from_string(&bytes(uuid)).unwrap())),
        }),
        "MongoDB\\BSON\\Int64" => Ok(bson::Int64::new(ops::to_int(&a[0])).object()),
        "MongoDB\\BSON\\Timestamp" => bson::Timestamp::new(ops::to_int(&a[0]), ops::to_int(&a[1]))
            .map(bson::Timestamp::object),
        "MongoDB\\BSON\\Regex" => {
            bson::Regex::new(&bytes(&a[0]), &a.get(1).map(bytes).unwrap_or_default())
                .map(bson::Regex::object)
        }
        "MongoDB\\BSON\\Javascript" => bson::Javascript::new(
            &bytes(&a[0]),
            a.get(1).filter(|scope| !scope.is_null()).cloned(),
        )
        .map(bson::Javascript::object),
        "MongoDB\\Driver\\WriteConcern" => (|| {
            WriteConcern::new(&a[0], argument(a, 1)?, argument(a, 2)?).map(WriteConcern::object)
        })(),
        "MongoDB\\Driver\\ReadConcern" => {
            argument(a, 0).map(|level| ReadConcern::new(level).object())
        }
        "MongoDB\\Driver\\ReadPreference" => (|| {
            ReadPreference::with_options(argument(a, 0)?, argument(a, 1)?, argument(a, 2)?)
                .map(ReadPreference::object)
        })(),
        _ => return None,
    })
}

fn manager(value: &Value) -> &Arc<DocumentManager> {
    native::<Arc<DocumentManager>>(value).expect("a document manager")
}

fn new_odm(class: &str, a: &[Value]) -> Option<R> {
    if let Some(stage) = super::functions::new_stage(class, a) {
        return Some(stage);
    }
    Some(match class {
        "Configuration" => ConfigurationHandle::new(Configuration::new()).into_php(),
        "Mapping\\ClassMetadata" => argument::<String>(a, 0)
            .map(|name| {
                // The class of a test is one without a declaration here.
                if name.ends_with("Test")
                    && !php2rs_doctrine_persistence::php_reflection::class_exists(&name)
                {
                    super::class(Box::leak(name.clone().into_boxed_str())).declare();
                }
                name
            })
            .as_deref()
            .map_err(Clone::clone)
            .and_then(ClassMetadata::new)
            .map(Arc::new)
            .into_php(),
        "Mapping\\ClassMetadataFactory" => {
            objects::MetadataFactoryHandle(Arc::default()).into_php()
        }
        "Query\\Builder" => manager(&a[0]).to_php_builder(&param(a, 1)),
        "Query\\Expr" => Ok(query::Expr::new(manager(&a[0]).clone()).into()),
        "PersistentCollection" => {
            let collection: Object = a[0].object().clone();
            let collection = PersistentCollection::new(collection, manager(&a[1]));
            Ok(Value::Object(collection))
        }
        "Iterator\\CachingIterator" => php_iterator(&a[0])
            .and_then(CachingIterator::new)
            .into_php(),
        "Iterator\\UnrewindableIterator" => php_iterator(&a[0])
            .and_then(UnrewindableIterator::new)
            .and_then(|iterator| {
                let iterator: Box<dyn php2rs_doctrine_mongodb_odm::iterator::ResultIterator> =
                    Box::new(iterator);
                iterator.into_php()
            }),
        _ => return None,
    })
}

trait ToPhpBuilder {
    fn to_php_builder(&self, name: &Value) -> R;
}

impl ToPhpBuilder for Arc<DocumentManager> {
    fn to_php_builder(&self, name: &Value) -> R {
        self.to_php()?.call("createQueryBuilder", args![name])
    }
}

trait ToPhp {
    fn to_php(&self) -> R;
}

impl ToPhp for Arc<DocumentManager> {
    fn to_php(&self) -> R {
        self.clone().into_php()
    }
}

/// The iterator of a PHP value.
pub fn php_iterator(
    value: &Value,
) -> R<Box<dyn php2rs_compatibility_tools::value::iteration::PhpIterator + Send>> {
    Ok(Box::new(super::functions::MethodIterator::new(value)?))
}

/// `$class::$name(...$arguments)`.
pub fn call_static(class: &str, name: &str, a: &[Value]) -> R {
    if let Some(body) = classes::static_method(class, name) {
        return body(a);
    }
    if let Some(answer) = native_static(class, name, a) {
        return answer;
    }
    if let Some(info) = php2rs_doctrine_persistence::php_reflection::class_info(class)
        && let Some(case) = info.cases().first()
        && let Some(answer) = case.call_method(name, a)
    {
        return answer;
    }
    error(format!("Call to undefined method {class}::{name}()"))
}

fn native_static(class: &str, name: &str, a: &[Value]) -> Option<R> {
    if let Some(answer) = super::bases::call_static(class, name, a) {
        return Some(answer);
    }
    Some(match (class, name) {
        ("DateTime" | "DateTimeImmutable", "createFromFormat") if text(&a[0]) == "U.u" => {
            let time = text(&a[1]);
            let (seconds, micros) = time.split_once('.').unwrap();
            let date = DateTimeImmutable::from_timestamp(
                seconds.parse().unwrap(),
                format!("{micros:0<6}").parse().unwrap(),
                TimeZone::identifier("UTC").unwrap(),
            );
            Ok(if class == "DateTime" {
                DateTime::object(date)
            } else {
                date.object()
            })
        }
        ("DateTime" | "DateTimeImmutable", "createFromFormat") => {
            let date = if text(&a[0]) == "U" {
                let time = format!("@{}", text(&a[1]));
                date_create::date_create(time.as_bytes(), None)
                    .unwrap()
                    .ok()
            } else {
                date_create::create_from_format(&bytes(&a[0]), &bytes(&a[1]), zone(a.get(2)))
                    .unwrap()
            };
            Ok(match date {
                Some(date) if class == "DateTime" => DateTime::object(date),
                Some(date) => date.object(),
                None => Value::Bool(false),
            })
        }
        (class, "getDateTime") => super::library::get_date_time(class, &a[0])?,
        ("DateTimeImmutable", "createFromMutable") => Ok(a[0]
            .object()
            .downcast_ref::<DateTime>()
            .unwrap()
            .get()
            .object()),
        ("MongoDB\\BSON\\Document", "fromJSON") => {
            bson::Document::from_json(&bytes(&a[0])).map(bson::Document::object)
        }
        ("MongoDB\\BSON\\Document", "fromPHP") => {
            bson::Document::from_php(&a[0]).map(bson::Document::object)
        }
        ("Doctrine\\ODM\\MongoDB\\DocumentManager", "create") => super::test_case::create(a),
        ("Doctrine\\ODM\\MongoDB\\Types\\Type", _) => type_static(name, a)?,
        _ => return None,
    })
}

/// A class of types that a test declares.
#[derive(Debug)]
struct DeclaredType {
    class: String,
    object: Value,
}

impl types::Type for DeclaredType {
    fn class(&self) -> &str {
        &self.class
    }

    fn convert_to_database_value(&self, value: &Value) -> R {
        self.object.call("convertToDatabaseValue", args![value])
    }

    fn convert_to_php_value(&self, value: &Value) -> R {
        self.object.call("convertToPHPValue", args![value])
    }

    fn closure_to_php(&self, value: &Value) -> R {
        self.object.call("convertToPHPValue", args![value])
    }

    fn diff(&self, old: &Value, new: &Value) -> Option<R> {
        self.object
            .is("Doctrine\\ODM\\MongoDB\\Types\\Incrementable")
            .then(|| self.object.call("diff", args![old, new]))
    }

    fn next_version(&self, current: &Value) -> Option<R> {
        self.object
            .is("Doctrine\\ODM\\MongoDB\\Types\\Versionable")
            .then(|| self.object.call("getNextVersion", args![current]))
    }
}

/// The type of a class name.
fn declared_type(class: &Value) -> R<types::TypeRef> {
    let class = text(class);
    if let Some((_, known)) = types::get_types_map()
        .into_iter()
        .map(|(name, class)| (class, name))
        .find(|(known, _)| *known == class)
    {
        return types::get_type(&known);
    }
    Ok(Arc::new(DeclaredType {
        object: new(&class, &[])?,
        class,
    }))
}

fn type_static(name: &str, a: &[Value]) -> Option<R> {
    Some(match name {
        "getType" => argument(a, 0)
            .and_then(types::get_type)
            .map(TypeHandle)
            .into_php(),
        "hasType" => argument(a, 0).map(types::has_type).into_php(),
        "registerType" => declared_type(&a[1]).map(|kind| {
            types::register_type(&text(&a[0]), kind);
            Value::Null
        }),
        "addType" => declared_type(&a[1])
            .and_then(|kind| types::add_type(&text(&a[0]), kind))
            .into_php(),
        "overrideType" => declared_type(&a[1])
            .and_then(|kind| types::override_type(&text(&a[0]), kind))
            .into_php(),
        "getTypesMap" => objects::by_name(types::get_types_map()),
        "getTypeFromPHPVariable" => types::get_type_from_php_variable(&a[0])
            .map(TypeHandle)
            .into_php(),
        "convertPHPToDatabaseValue" => types::convert_php_to_database_value(&a[0]),
        _ => return None,
    })
}

/// A case of an enumeration of the library.
pub fn native_enum_case(class: &str, case: &str) -> Option<Value> {
    if class == "MongoDB\\BSON\\VectorType" {
        return super::bases::VECTOR_TYPES
            .into_iter()
            .find(|kind| kind.name() == case)
            .map(bson::VectorType::value);
    }
    let class = match class {
        "Doctrine\\ODM\\MongoDB\\Mapping\\Annotations\\EncryptQuery" => {
            "Doctrine\\ODM\\MongoDB\\Mapping\\EncryptQuery"
        }
        class => class,
    };
    let cases: &[(&str, &str)] = match class {
        "Doctrine\\ODM\\MongoDB\\Mapping\\EncryptQuery" => {
            &[("Equality", "equality"), ("Range", "range")]
        }
        "Doctrine\\ODM\\MongoDB\\Mapping\\TimeSeries\\Granularity" => &[
            ("Seconds", "seconds"),
            ("Minutes", "minutes"),
            ("Hours", "hours"),
        ],
        _ => return None,
    };
    let (name, value) = cases.iter().find(|(name, _)| *name == case)?;
    Some(Value::new_object(
        php2rs_compatibility_tools::value::object::EnumCase::new(
            class,
            *name,
            Some(Value::from(*value)),
        ),
    ))
}

/// The classes that an object of the libraries is an instance of, when the
/// object does not know them.
pub fn is(object: &Object, class: &str) -> bool {
    if object.class().ends_with("InvalidArgumentException") && class == "InvalidArgumentException" {
        return true;
    }
    matches!(
        (object.class(), class),
        ("Closure", "callable")
            | (
                "Doctrine\\Common\\Collections\\ArrayCollection",
                "Doctrine\\Common\\Collections\\Collection" | "Traversable" | "Countable"
            )
            | (
                "Doctrine\\ODM\\MongoDB\\PersistentCollection",
                "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface"
                    | "Doctrine\\Common\\Collections\\Collection"
            )
    )
}

/// `clone $object`, for the objects that are no documents.
pub fn clone(object: &Object) -> Option<R> {
    let this = Value::Object(object.clone());
    if let Some(date) = object.downcast_ref::<DateTime>() {
        return Some(Ok(DateTime::object(date.get())));
    }
    if let Some(collection) = PersistentCollection::from_object(object) {
        return Some(
            collection
                .clone_collection()
                .map(|copy| Value::Object(copy)),
        );
    }
    if let Some(builder) = native::<objects::QueryBuilder>(&this) {
        return Some(builder.0.lock().unwrap().clone().into_php());
    }
    if let Some(query) = native::<objects::QueryHandle>(&this) {
        return Some(query.0.lock().unwrap().clone().into_php());
    }
    None
}

fn date_of(object: &Object) -> Option<DateTimeImmutable> {
    object
        .downcast_ref::<DateTime>()
        .map(DateTime::get)
        .or_else(|| object.downcast_ref::<DateTimeImmutable>().cloned())
}

/// A method that the Rust object does not have by name.
pub fn call(this: &Value, name: &str, a: &[Value]) -> Option<R> {
    if let Some(answer) = objects::call(this, name, a) {
        return Some(answer);
    }
    let object = this.object();
    if let Some(date) = date_of(object) {
        return super::library::date_method(this, &date, name, a);
    }
    if let Some(generator) = object.downcast_ref::<GeneratorObject>()
        && let Some(answer) = super::library::generator(generator, name, a)
    {
        return Some(answer);
    }
    if let Some(collection) = PersistentCollection::of(this)
        && let Some(answer) = super::library::persistent_collection(collection, name, a)
    {
        return Some(answer);
    }
    if object.class() == "Doctrine\\ODM\\MongoDB\\Query\\Expr" && name == "setClassMetadata" {
        return Some(argument(a, 0).map(|class: Arc<ClassMetadata>| {
            query::Expr::change(this, |expr| expr.set_class_metadata(class)).unwrap();
            this.clone()
        }));
    }
    if let Some(repository) = object.downcast_ref::<RepositoryObject>()
        && let Some(answer) = repository_method(&repository.0, name, a)
            .or_else(|| super::library::repository_method(&repository.0, name, a))
    {
        return Some(answer);
    }
    if let Some(closure) = object.downcast_ref::<Closure>() {
        return (name == "__invoke").then(|| closure.call(a));
    }
    if (this.is("Doctrine\\Common\\Collections\\Collection"))
        && let Some(answer) = collection(this, name, a)
    {
        return Some(answer);
    }
    None
}

/// The methods of `DocumentRepository`.
fn repository_method(this: &Arc<DocumentRepository>, name: &str, a: &[Value]) -> Option<R> {
    let array = |index: usize| argument::<Option<&PhpArray>>(a, index);
    Some((|| match name {
        "find" => match a.get(1).filter(|mode| !mode.is_null()) {
            None => this.find(&a[0]).into_php(),
            Some(mode) => this
                .find_with_lock(&a[0], ops::to_int(mode), a.get(2))
                .into_php(),
        },
        "findAll" => this.find_all().into_php(),
        "findBy" => this
            .find_by(argument(a, 0)?, array(1)?, argument(a, 2)?, argument(a, 3)?)
            .into_php(),
        "findOneBy" => this.find_one_by(argument(a, 0)?, array(1)?).into_php(),
        "getClassName" => this.get_class_name().into_php(),
        "getDocumentName" => this.get_document_name().into_php(),
        "getDocumentManager" => this.get_document_manager().into_php(),
        "clear" => this.clear().into_php(),
        "createQueryBuilder" => this.create_query_builder().into_php(),
        "createAggregationBuilder" => this.create_aggregation_builder().map(Into::into),
        "createViewAggregation" => this.call(name, a),
        "matching" => super::bases::criteria(a, |criteria| this.matching(criteria))
            .map(|found| ArrayCollectionObject::value(found.to_array())),
        _ => Err(Thrown::new("", "", 0)),
    })())
    .filter(|answer: &R| !matches!(answer, Err(thrown) if thrown.class.is_empty()))
}

/// The methods of a collection that take a closure.
fn collection(this: &Value, name: &str, a: &[Value]) -> Option<R> {
    // `createFrom()`: a collection of the same class.
    let new_collection = |elements: PhpArray| {
        let inner = PersistentCollection::of(this).map_or_else(
            || this.clone(),
            |collection| Value::Object(collection.unwrap()),
        );
        if inner.class() == "Doctrine\\Common\\Collections\\ArrayCollection"
            || !matches!(classes::new_declared(&inner.class(), &[]), Some(Ok(_)))
        {
            return ArrayCollectionObject::value(elements);
        }
        classes::new_declared(&inner.class(), args![elements])
            .unwrap()
            .unwrap()
    };
    let pairs = || this.each();
    Some((|| {
        Ok(match name {
            "map" => {
                let mut elements = PhpArray::new();
                for (key, value) in pairs()? {
                    elements.insert(super::key(&key), a[0].invoke(&[value])?);
                }
                new_collection(elements)
            }
            "filter" => {
                let mut elements = PhpArray::new();
                for (key, value) in pairs()? {
                    if a[0].invoke(&[value.clone(), key.clone()])?.is_truthy() {
                        elements.insert(super::key(&key), value);
                    }
                }
                new_collection(elements)
            }
            "exists" => {
                for (key, value) in pairs()? {
                    if a[0].invoke(&[key, value])?.is_truthy() {
                        return Ok(Value::Bool(true));
                    }
                }
                Value::Bool(false)
            }
            "forAll" => {
                for (key, value) in pairs()? {
                    if !a[0].invoke(&[key, value])?.is_truthy() {
                        return Ok(Value::Bool(false));
                    }
                }
                Value::Bool(true)
            }
            "matching" => {
                super::bases::criteria(a, |criteria| match PersistentCollection::of(this) {
                    Some(collection) => collection.matching(criteria),
                    None => ArrayCollectionObject::from_value(this)
                        .unwrap()
                        .lock()
                        .matching(criteria),
                })
                .map(|found| ArrayCollectionObject::value(found.to_array()))?
            }
            "getIterator" => {
                let elements = pairs()?
                    .into_iter()
                    .map(|(key, value)| (super::key(&key), value))
                    .collect::<PhpArray>();
                new("ArrayIterator", args![elements])?
            }
            _ => return Err(Thrown::new("", "", 0)),
        })
    })())
    .filter(|answer: &R| !matches!(answer, Err(thrown) if thrown.class.is_empty()))
}

pub fn get(this: &Value, name: &str) -> Option<R> {
    if let Some(unit) = native::<objects::UnitOfWorkHandle>(this) {
        return super::library::unit_of_work_property(unit, name).map(Ok);
    }
    objects::get(this, name)
}

pub fn set(this: &Value, name: &str, value: &Value) -> Option<R<()>> {
    objects::set(this, name, value)
}

macro_rules! by_php_name {
    ($name:expr; $($php:literal => $answer:expr,)*) => {
        match $name.to_ascii_lowercase().as_str() {
            $($php => $answer,)*
            _ => return None,
        }
    };
}

/// `Doctrine\ODM\MongoDB\SchemaManager`.
pub fn schema_manager(this: &SchemaManagerHandle, name: &str, a: &[Value]) -> Option<R> {
    let flag = |index: usize, default: bool| a.get(index).map_or(default, Value::is_truthy);
    let concern = |index: usize| a.get(index).filter(|value| !value.is_null());
    Some((|| {
        let time = |index: usize| argument::<Option<i64>>(a, index);
        by_php_name_or(name, &mut |name| {
            Some(match name {
                "ensureindexes" => this.ensure_indexes(time(0)?, concern(1), flag(2, false)),
                "updateindexes" => this.update_indexes(time(0)?, concern(1)),
                "deleteindexes" => this.delete_indexes(time(0)?, concern(1)),
                "createcollections" => this.create_collections(time(0)?, concern(1)),
                "dropcollections" => this.drop_collections(time(0)?, concern(1)),
                "dropdatabases" => this.drop_databases(time(0)?, concern(1)),
                "createsearchindexes" => this.create_search_indexes(),
                "updatesearchindexes" => this.update_search_indexes(),
                "enableshardingfordbbydocumentname" => {
                    this.enable_sharding_for_db_by_document_name(argument(a, 0)?)
                }
                "deletesearchindexes" => this.delete_search_indexes(),
                "updatevalidators" => this.update_validators(time(0)?, concern(1)),
                "ensuresharding" => this.ensure_sharding(concern(0)),
                "updatedocumentindexes" => {
                    this.update_document_indexes(argument(a, 0)?, time(1)?, concern(2))
                }
                "ensuredocumentindexes" => this.ensure_document_indexes(
                    argument(a, 0)?,
                    time(1)?,
                    concern(2),
                    flag(3, false),
                ),
                "deletedocumentindexes" => {
                    this.delete_document_indexes(argument(a, 0)?, time(1)?, concern(2))
                }
                "createdocumentcollection" => {
                    this.create_document_collection(argument(a, 0)?, time(1)?, concern(2))
                }
                "dropdocumentcollection" => {
                    this.drop_document_collection(argument(a, 0)?, time(1)?, concern(2))
                }
                "dropdocumentdatabase" => {
                    this.drop_document_database(argument(a, 0)?, time(1)?, concern(2))
                }
                "createdocumentsearchindexes" => {
                    this.create_document_search_indexes(argument(a, 0)?)
                }
                "updatedocumentsearchindexes" => {
                    this.update_document_search_indexes(argument(a, 0)?)
                }
                "deletedocumentsearchindexes" => {
                    this.delete_document_search_indexes(argument(a, 0)?)
                }
                "waitforsearchindexes" => {
                    let classes: Option<Vec<String>> = argument(a, 0)?;
                    let classes: Option<Vec<&str>> = classes
                        .as_ref()
                        .map(|classes| classes.iter().map(String::as_str).collect());
                    this.wait_for_search_indexes(
                        classes.as_deref(),
                        a.get(1).map_or(10_000, ops::to_int),
                        a.get(2).map_or(100, ops::to_int),
                    )
                }
                "ensuredocumentsharding" => {
                    this.ensure_document_sharding(argument(a, 0)?, concern(1))
                }
                "updatedocumentvalidator" => {
                    this.update_document_validator(argument(a, 0)?, time(1)?, concern(2))
                }
                "getdocumentindexes" => {
                    return this
                        .get_document_indexes(argument(a, 0)?)
                        .into_php()
                        .map(Some);
                }
                "ismongoindexequivalenttodocumentindex" => {
                    let info = a[0]
                        .object()
                        .downcast_ref::<php2rs_mongodb_mongodb::model::IndexInfo>()
                        .unwrap();
                    return Ok(Some(Value::Bool(
                        SchemaManager::is_mongo_index_equivalent_to_document_index(
                            info,
                            argument(a, 1)?,
                        ),
                    )));
                }
                _ => return Ok(None),
            })
            .transpose()
            .map(|done| done.map(|()| Value::Null))
        })
    })())
    .and_then(R::transpose)
}

/// Runs the body with the name in lowercase.
fn by_php_name_or(name: &str, body: &mut dyn FnMut(&str) -> R<Option<Value>>) -> R<Option<Value>> {
    body(&name.to_ascii_lowercase())
}

/// A filter whose class a test declares.
#[derive(Debug)]
struct DeclaredFilter {
    manager: Value,
    object: Value,
    parameters: Arc<query::FilterParameters>,
}

impl query::BsonFilter for DeclaredFilter {
    fn class(&self) -> &str {
        self.object.object().class()
    }

    fn parameters(&self) -> &query::FilterParameters {
        &self.parameters
    }

    fn add_filter_criteria(&self, class: &ClassMetadata) -> R<PhpArray> {
        self.object.set("parameters", self.parameters.all())?;
        let metadata = class.name().to_owned();
        let metadata = self.manager.call("getClassMetadata", args![metadata])?;
        let criteria = self.object.call("addFilterCriteria", args![metadata])?;
        argument(&[criteria], 0)
    }
}

/// `Doctrine\ODM\MongoDB\Configuration`.
pub fn configuration(
    this: &ConfigurationHandle,
    object: &Value,
    name: &str,
    a: &[Value],
) -> Option<R> {
    let string = || text(&param(a, 0));
    let int = || ops::to_int(&param(a, 0));
    let flag = || a.first().is_none_or(Value::is_truthy);
    let set = |answer: R<()>| answer.map(|()| object.clone());
    Some(by_php_name! { name;
        "setmetadatadriverimpl" => {
            let driver = native::<super::bases::DriverHandle>(&a[0]).unwrap().driver.clone();
            this.write(|c| c.set_metadata_driver_impl(driver));
            Ok(Value::Null)
        },
        "getdriveroptions" => this.read(Configuration::get_driver_options).into_php(),
        "setdefaultdb" => {
            this.write(|c| c.set_default_db(&string()));
            Ok(Value::Null)
        },
        "getdefaultdb" => this.read(|c| c.get_default_db().into_php()),
        "getdefaultcommitoptions" => this.read(Configuration::get_default_commit_options).into_php(),
        "setdefaultcommitoptions" => {
            argument(a, 0).map(|options| this.write(|c| c.set_default_commit_options(options))).into_php()
        },
        "setproxydir" => { this.write(|c| c.set_proxy_dir(&string())); Ok(Value::Null) },
        "getproxydir" => this.read(|c| c.get_proxy_dir().into_php()),
        "setproxynamespace" => { this.write(|c| c.set_proxy_namespace(&string())); Ok(Value::Null) },
        "getproxynamespace" => this.read(|c| c.get_proxy_namespace().into_php()),
        "sethydratordir" => { this.write(|c| c.set_hydrator_dir(&string())); Ok(Value::Null) },
        "gethydratordir" => this.read(|c| c.get_hydrator_dir().into_php()),
        "sethydratornamespace" => { this.write(|c| c.set_hydrator_namespace(&string())); Ok(Value::Null) },
        "gethydratornamespace" => this.read(|c| c.get_hydrator_namespace().into_php()),
        "setpersistentcollectiondir" => { this.write(|c| c.set_persistent_collection_dir(&string())); Ok(Value::Null) },
        "getpersistentcollectiondir" => this.read(|c| c.get_persistent_collection_dir().into_php()),
        "setpersistentcollectionnamespace" => { this.write(|c| c.set_persistent_collection_namespace(&string())); Ok(Value::Null) },
        "getpersistentcollectionnamespace" => this.read(|c| c.get_persistent_collection_namespace().into_php()),
        "setautogenerateproxyclasses" => { this.write(|c| c.set_auto_generate_proxy_classes(int())); Ok(Value::Null) },
        "getautogenerateproxyclasses" => this.read(Configuration::get_auto_generate_proxy_classes).into_php(),
        "setautogeneratehydratorclasses" => { this.write(|c| c.set_auto_generate_hydrator_classes(int())); Ok(Value::Null) },
        "setautogeneratepersistentcollectionclasses" => { this.write(|c| c.set_auto_generate_persistent_collection_classes(int())); Ok(Value::Null) },
        "setusetransactionalflush" => { this.write(|c| c.set_use_transactional_flush(flag())); Ok(Value::Null) },
        "istransactionalflushenabled" => this.read(Configuration::is_transactional_flush_enabled).into_php(),
        "setuselazyghostobject" => set(this.write(|c| c.set_use_lazy_ghost_object(flag()))),
        "islazyghostobjectenabled" => this.read(Configuration::is_lazy_ghost_object_enabled).into_php(),
        "setusenativelazyobject" => { this.write(|c| c.set_use_native_lazy_object(flag())); Ok(Value::Null) },
        "isnativelazyobjectenabled" => this.read(Configuration::is_native_lazy_object_enabled).into_php(),
        "setdefaultdocumentrepositoryclassname" => this.write(|c| c.set_default_document_repository_class_name(&string())).into_php(),
        "getdefaultdocumentrepositoryclassname" => this.read(|c| c.get_default_document_repository_class_name().into_php()),
        "setdefaultgridfsrepositoryclassname" => this.write(|c| c.set_default_grid_fs_repository_class_name(&string())).into_php(),
        "getdefaultgridfsrepositoryclassname" => this.read(|c| c.get_default_grid_fs_repository_class_name().into_php()),
        "setkmsprovider" => argument(a, 0).and_then(|options| this.write(|c| c.set_kms_provider(options))).into_php(),
        "setdefaultmasterkey" => argument(a, 0).map(|key| this.write(|c| c.set_default_master_key(key))).into_php(),
        "setautoencryption" => argument(a, 0).and_then(|options| this.write(|c| c.set_auto_encryption(options))).into_php(),
        "getdefaultkmsprovider" => this.read(Configuration::get_default_kms_provider).into_php(),
        "getdefaultmasterkey" => this.read(Configuration::get_default_master_key).into_php(),
        "getclientencryptionoptions" => this.read(Configuration::get_client_encryption_options).into_php(),
        "setassertsearchindexexistsforemptyresult" => { this.write(|c| c.set_assert_search_index_exists_for_empty_result(flag())); Ok(Value::Null) },
        "assertsearchindexexistsforemptyresult" => this.read(Configuration::assert_search_index_exists_for_empty_result).into_php(),
        "setrepositoryfactory" => {
            let factory = super::library::repository_factory(&a[0]);
            this.write(|c| c.set_repository_factory(factory));
            Ok(Value::Null)
        },
        "getpersistentcollectionfactory" => {
            PartHandle::Collections(this.read(Configuration::get_persistent_collection_factory))
                .into_php()
        },
        "getpersistentcollectiongenerator" => this
            .read(Configuration::get_persistent_collection_generator)
            .map(PartHandle::CollectionClasses)
            .into_php(),
        "getfilterclassname" => this.read(|c| c.get_filter_class_name(&string()).into_php()),
        "getfilterparameters" => this.read(|c| c.get_filter_parameters(&string())).into_php(),
        "addfilter" => {
            let class_name = text(&a[1]);
            let class = class_name.clone();
            let filter = query::FilterClass {
                class_name,
                create: Arc::new(move |dm| {
                    let manager = dm.clone().into_php().unwrap();
                    Arc::new(DeclaredFilter {
                        object: new(&class, std::slice::from_ref(&manager)).unwrap(),
                        manager,
                        parameters: Arc::default(),
                    })
                }),
                parameters: argument(a, 2).unwrap(),
            };
            this.write(|c| c.add_filter(&string(), filter));
            Ok(Value::Null)
        },
    })
}

/// The names of the fields: a list of strings, or one array of them.
fn field_names(a: &[Value]) -> Vec<String> {
    match a {
        [Value::Array(names)] => names.values().map(text).collect(),
        names => names.iter().map(text).collect(),
    }
}

/// `Doctrine\ODM\MongoDB\Query\Builder`.
pub fn query_builder(
    this: &mut query::Builder,
    object: &Value,
    name: &str,
    a: &[Value],
) -> Option<R> {
    let value = |index: usize| param(a, index);
    let flag = |index: usize| a.get(index).is_none_or(Value::is_truthy);
    let names = |value: &Value| -> query::DocumentNames {
        match value {
            Value::Null => None::<&str>.into(),
            Value::Array(all) => {
                let all: Vec<String> = all.values().map(text).collect();
                let all: Vec<&str> = all.iter().map(String::as_str).collect();
                all.as_slice().into()
            }
            one => text(one).as_str().into(),
        }
    };
    let fields = || field_names(a);
    let string = || text(&param(a, 0));
    let int = || ops::to_int(&param(a, 0));
    match name.to_ascii_lowercase().as_str() {
        "getquery" => {
            return Some((|| this.get_query_with(argument(a, 0)?).into_php())());
        }
        "getqueryarray" => return Some(this.get_query_array().into_php()),
        "getnewobj" => return Some(this.get_new_obj().into_php()),
        "gettype" => {
            return Some(this.get_type().map(query::QueryType::number).into_php());
        }
        "expr" => return Some(Ok(this.expr().into())),
        "debug" => {
            return Some(Ok(match a.first() {
                None | Some(Value::Null) => Value::Array(this.debug().clone()),
                Some(part) => this.debug_part(&text(part)),
            }));
        }
        "count" => this.count(),
        "distinct" => this.distinct(&string()),
        "exclude" => this.exclude(fields().iter().map(String::as_str)),
        "select" => this.select(fields().iter().map(String::as_str)),
        "find" => this.find(names(&value(0))),
        "findandremove" => this.find_and_remove(names(&value(0))),
        "findandupdate" => this.find_and_update(names(&value(0))),
        "insert" => this.insert(names(&value(0))),
        "remove" => this.remove(names(&value(0))),
        "updateone" => this.update_one(names(&value(0))),
        "updatemany" => this.update_many(names(&value(0))),
        "hint" => this.hint(value(0)),
        "hydrate" => this.hydrate(flag(0)),
        "immortal" => this.immortal(flag(0)),
        "limit" => this.limit(int()),
        "maxtimems" => this.max_time_ms(int()),
        "pipeline" => this.pipeline(value(0)),
        "prime" => match &value(0) {
            Value::Bool(prime) => this.prime(*prime),
            Value::Object(function) => this.prime_with(primer(function.to_value())),
            Value::Null => this.prime(true),
            other => {
                return Some(Err(Thrown::new(
                    "InvalidArgumentException",
                    format!(
                        "$primer is not a boolean or callable, {} given",
                        other.debug_type()
                    ),
                    0,
                )));
            }
        },
        "readonly" => this.read_only(flag(0)),
        "refresh" => this.refresh(flag(0)),
        "returnnew" => this.return_new(flag(0)),
        "selectelemmatch" => this.select_elem_match(&string(), value(1)),
        "selectmeta" => this.select_meta(&string(), &text(&value(1))),
        "selectslice" => {
            this.select_slice(&string(), ops::to_int(&value(1)), argument(a, 2).unwrap())
        }
        "set" => this.set(value(0), flag(1)),
        "setreadpreference" => this.set_read_preference(
            value(0)
                .object()
                .downcast_ref::<ReadPreference>()
                .unwrap()
                .clone(),
        ),
        "setrewindable" => this.set_rewindable(flag(0)),
        "setqueryarray" => this.set_query_array(argument(a, 0).unwrap()),
        "skip" => this.skip(int()),
        "snapshot" => this.snapshot(flag(0)),
        "sort" => match &value(0) {
            Value::Array(fields) => this.sort_by(fields),
            field => this.sort(
                &text(field),
                if a.len() > 1 { value(1) } else { Value::Int(1) },
            ),
        },
        "sortmeta" => this.sort_meta(&string(), &text(&value(1))),
        "upsert" => this.upsert(flag(0)),
        lower => {
            // The methods of the expression.
            return this
                .call(lower, a)
                .map(|answer| answer.map(|value| value.unwrap_or_else(|| object.clone())));
        }
    };
    Some(this.take_error().map_or_else(|| Ok(object.clone()), Err))
}

/// `$primer` of `prime($primer)`: a closure.
pub fn primer(function: Value) -> Primer {
    Primer::new(move |dm, class, ids, hints| {
        function.invoke(&[
            dm.clone().into_php()?,
            class.clone().into_php()?,
            Value::Array(PhpArray::list(ids.iter().cloned())),
            Value::Array(hints.to_array()),
        ])?;
        Ok(())
    })
}

/// The methods of the MongoDB library that need more than a conversion of
/// their arguments.
pub fn library(this: &dyn Any, name: &str, a: &[Value]) -> Option<R> {
    let collection = this.downcast_ref::<Collection>()?;
    (name == "aggregate").then(|| {
        let pipeline: &PhpArray = argument(a, 0)?;
        collection
            .aggregate(pipeline, argument(a, 1)?)
            .map(php2rs_mongodb_mongodb::model::ResultCursor::object)
    })
}

/// `date_default_timezone_get()`.
pub fn default_zone() -> TimeZone {
    date_default_timezone_get()
}

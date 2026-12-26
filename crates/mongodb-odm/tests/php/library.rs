//! More of the library's classes: iterators, factories, generators and
//! tools.
//!
//! Upstream: none

use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::datetime::{DateTime, DateTimeImmutable, TimeZone};
use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::object::GenericObject;
use php2rs_compatibility_tools::value::stream::Resource;
use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, Thrown, Value, date_create, ops,
};
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_mongodb_odm::id::{
    GeneratorObject, IdGenerator, IncrementGenerator, ObjectIdGenerator, UuidGenerator,
};
use php2rs_doctrine_mongodb_odm::iterator::{
    HydratingIterator, PrimingIterator, ResultIterator, ResultIteratorObject,
};
use php2rs_doctrine_mongodb_odm::mapping::class_metadata::ClassMetadata;
use php2rs_doctrine_mongodb_odm::mapping::class_metadata_factory::ClassMetadataFactory;
use php2rs_doctrine_mongodb_odm::object::DocumentObject;
use php2rs_doctrine_mongodb_odm::persistent_collection::PersistentCollection;
use php2rs_doctrine_mongodb_odm::persistent_collection::factory::{
    DefaultPersistentCollectionFactory, PersistentCollectionFactory,
};
use php2rs_doctrine_mongodb_odm::persistent_collection::generator::{
    DefaultPersistentCollectionGenerator, PersistentCollectionGenerator,
};
use php2rs_doctrine_mongodb_odm::persisters::collection_persister::CollectionPersister;
use php2rs_doctrine_mongodb_odm::persisters::document_persister::DocumentPersister;
use php2rs_doctrine_mongodb_odm::persisters::persistence_builder::PersistenceBuilder;
use php2rs_doctrine_mongodb_odm::query::ReferencePrimer;
use php2rs_doctrine_mongodb_odm::repository::{
    DefaultRepositoryFactory, RepositoryFactory, RepositoryObject, UploadOptions,
};
use php2rs_doctrine_mongodb_odm::tools::ResolveTargetDocumentListener;
use php2rs_doctrine_mongodb_odm::types::{DateImmutableType, DateType};
use php2rs_doctrine_mongodb_odm::unit_of_work::{Hints, UnitOfWork};
use php2rs_doctrine_mongodb_odm::utility::EncryptedFieldsMapGenerator;
use php2rs_doctrine_mongodb_odm::{DocumentManager, DocumentRepository, event, hydrator};
use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_doctrine_persistence::mapping::{
    AbstractClassMetadataFactory, ClassMetadataFactoryState, ReflectionService,
};
use php2rs_mongodb_mongodb::builder::Pipeline;
use php2rs_mongodb_mongodb::model::{CollectionInfo, IndexInfo};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::Manager;

use super::natives::{php_iterator, primer};
use super::objects::{
    self, Event, FiltersHandle, IntoPhp, MetadataFactoryHandle, Native, UnitOfWorkHandle, argument,
    native, wrap,
};
use super::{Php, R, ToValue, args, array, child_classes, error, param, text};

const ODM: &str = "Doctrine\\ODM\\MongoDB\\";

/// An `ArrayIterator`, or a generator that has given its elements before.
#[derive(Debug)]
pub struct Iter {
    elements: Vec<(Value, Value)>,
    position: Mutex<usize>,
    /// What the generator throws after its last element.
    thrown: Option<Thrown>,
    generator: bool,
    /// The generator has run to its end.
    closed: Mutex<bool>,
}

impl Iter {
    fn new(elements: Vec<(Value, Value)>, generator: bool, thrown: Option<Thrown>) -> Self {
        Self {
            elements,
            position: Mutex::new(0),
            thrown,
            generator,
            closed: Mutex::new(false),
        }
    }

    /// The generator with these elements.
    pub fn generator(elements: Vec<(Value, Value)>, thrown: Option<Thrown>) -> Value {
        wrap(Self::new(elements, true, thrown))
    }

    fn valid(&self) -> R<bool> {
        let position = *self.position.lock().unwrap();
        if position < self.elements.len() {
            return Ok(true);
        }
        *self.closed.lock().unwrap() = true;
        match &self.thrown {
            Some(thrown) if position == self.elements.len() => {
                *self.position.lock().unwrap() += 1;
                Err(thrown.clone())
            }
            _ => Ok(false),
        }
    }

    fn rewind(&self) -> R<()> {
        if !self.generator {
            *self.position.lock().unwrap() = 0;
            return Ok(());
        }
        if *self.position.lock().unwrap() > 0 {
            return Err(Thrown::new(
                "Exception",
                "Cannot rewind a generator that was already run",
                0,
            ));
        }
        Ok(())
    }
}

impl Native for Iter {
    fn class_name(&self) -> String {
        if self.generator {
            "Generator"
        } else {
            "ArrayIterator"
        }
        .to_owned()
    }

    fn parents(&self) -> &'static [&'static str] {
        &["Iterator", "Traversable"]
    }

    fn call(&self, _: &Value, name: &str, _: &[Value]) -> Option<R> {
        let at = || {
            let position = *self.position.lock().unwrap();
            self.elements.get(position).cloned().unwrap_or_default()
        };
        Some(match name {
            "rewind" => self.rewind().into_php(),
            "valid" => self.valid().into_php(),
            "current" => self.valid().map(|_| at().1),
            "key" => self.valid().map(|_| at().0),
            "next" => {
                *self.position.lock().unwrap() += 1;
                self.valid().map(|_| Value::Null)
            }
            "count" => self.elements.len().into_php(),
            "getArrayCopy" => Ok(Value::Array(
                self.elements
                    .iter()
                    .map(|(key, value)| (super::key(key), value.clone()))
                    .collect(),
            )),
            _ => return None,
        })
    }

    fn pairs(&self) -> Option<R<Vec<(Value, Value)>>> {
        if !self.generator {
            return Some(Ok(self.elements.clone()));
        }
        if *self.closed.lock().unwrap() {
            return Some(Err(Thrown::new(
                "Exception",
                "Cannot traverse an already closed generator",
                0,
            )));
        }
        if let Err(thrown) = self.rewind() {
            return Some(Err(thrown));
        }
        *self.closed.lock().unwrap() = true;
        *self.position.lock().unwrap() = self.elements.len() + 1;
        Some(match &self.thrown {
            Some(thrown) => Err(thrown.clone()),
            None => Ok(self.elements.clone()),
        })
    }
}

/// A part of the library that its document manager makes.
#[derive(Debug, Clone)]
pub enum PartHandle {
    Hydrators(Arc<DocumentManager>),
    Proxies(Arc<DocumentManager>),
    ClassNames,
    Collections(Arc<dyn PersistentCollectionFactory>),
    CollectionClasses(Arc<dyn PersistentCollectionGenerator>),
    EncryptedFields(Encrypted),
    Listener(Arc<ResolveTargetDocumentListener>),
}

/// The factory that `EncryptedFieldsMapGenerator` asks.
#[derive(Clone)]
pub struct Encrypted(Arc<dyn AbstractClassMetadataFactory<Metadata = ClassMetadata>>);

impl std::fmt::Debug for Encrypted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Encrypted")
    }
}

fn encrypted_factory(factory: &Value) -> Encrypted {
    Encrypted(match native::<MetadataFactoryHandle>(factory) {
        Some(factory) => factory.0.clone(),
        None => Arc::new(SomeClasses {
            factory: factory.get("classMetadataFactory").unwrap(),
            names: factory.get("classNames").unwrap(),
            state: ClassMetadataFactoryState::new(),
        }),
    })
}

/// The anonymous factory of `EncryptedFieldsMapGeneratorTest`: another
/// factory's metadata, of some classes only.
struct SomeClasses {
    factory: Value,
    names: Value,
    state: ClassMetadataFactoryState<ClassMetadata>,
}

impl SomeClasses {
    fn factory(&self) -> &ClassMetadataFactory {
        &native::<MetadataFactoryHandle>(&self.factory).unwrap().0
    }
}

impl AbstractClassMetadataFactory for SomeClasses {
    type Metadata = ClassMetadata;

    fn factory_state(&self) -> &ClassMetadataFactoryState<ClassMetadata> {
        &self.state
    }

    fn get_all_metadata(&self) -> R<Vec<Arc<ClassMetadata>>> {
        self.names
            .each()?
            .iter()
            .map(|(_, name)| self.get_metadata_for(&text(name)))
            .collect()
    }

    fn get_metadata_for(&self, class_name: &str) -> R<Arc<ClassMetadata>> {
        self.factory().get_metadata_for(class_name)
    }

    fn initialize(&self) -> R<()> {
        Ok(())
    }

    fn get_driver(&self) -> R<Arc<dyn MappingDriver>> {
        self.factory().get_driver()
    }

    fn wakeup_reflection(&self, _: &Arc<ClassMetadata>, _: &dyn ReflectionService) -> R<()> {
        Ok(())
    }

    fn initialize_reflection(&self, _: &Arc<ClassMetadata>, _: &dyn ReflectionService) -> R<()> {
        Ok(())
    }

    fn is_entity(&self, class: &ClassMetadata) -> bool {
        self.factory().is_entity(class)
    }

    fn do_load_metadata(
        &self,
        class: &Arc<ClassMetadata>,
        parent: Option<&Arc<ClassMetadata>>,
        root_entity_found: bool,
        non_superclass_parents: &[String],
    ) -> R<()> {
        self.factory()
            .do_load_metadata(class, parent, root_entity_found, non_superclass_parents)
    }

    fn new_class_metadata_instance(&self, class_name: &str) -> R<Arc<ClassMetadata>> {
        self.factory().new_class_metadata_instance(class_name)
    }
}

impl Native for PartHandle {
    fn class_name(&self) -> String {
        let name = match self {
            Self::Hydrators(_) => "Hydrator\\HydratorFactory",
            Self::Proxies(_) => "Proxy\\Factory\\NativeLazyObjectFactory",
            Self::ClassNames => "Proxy\\Resolver\\CachingClassNameResolver",
            Self::Collections(_) => "PersistentCollection\\DefaultPersistentCollectionFactory",
            Self::CollectionClasses(_) => {
                "PersistentCollection\\DefaultPersistentCollectionGenerator"
            }
            Self::EncryptedFields(_) => "Utility\\EncryptedFieldsMapGenerator",
            Self::Listener(_) => "Tools\\ResolveTargetDocumentListener",
        };
        format!("{ODM}{name}")
    }

    fn parents(&self) -> &'static [&'static str] {
        match self {
            Self::Proxies(_) => &["Doctrine\\ODM\\MongoDB\\Proxy\\Factory\\ProxyFactory"],
            Self::ClassNames => &["Doctrine\\ODM\\MongoDB\\Proxy\\Resolver\\ClassNameResolver"],
            Self::Collections(_) => {
                &["Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionFactory"]
            }
            Self::CollectionClasses(_) => {
                &["Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionGenerator"]
            }
            _ => &[],
        }
    }

    fn address(&self) -> Option<usize> {
        match self {
            Self::Collections(factory) => Some(Arc::as_ptr(factory).cast::<()>() as usize),
            Self::CollectionClasses(generator) => {
                Some(Arc::as_ptr(generator).cast::<()>() as usize)
            }
            _ => None,
        }
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        Some(match (self, name) {
            (Self::Hydrators(dm), "hydrate") => (|| {
                hydrator::hydrate(dm, argument(a, 0)?, argument(a, 1)?, argument(a, 2)?).into_php()
            })(),
            (Self::Proxies(_), "generateProxyClasses") => a[0].count().into_php(),
            (Self::ClassNames, "getRealClass" | "resolveClassName") => Ok(a[0].clone()),
            (Self::Collections(factory), "create") => (|| {
                let dm = native::<Arc<DocumentManager>>(&a[0]).unwrap();
                factory
                    .create(dm, argument(a, 1)?, argument(a, 2)?)
                    .map(|collection| Value::Object(collection))
            })(),
            (Self::CollectionClasses(generator), "loadClass") => generator
                .load_class(&text(&a[0]), ops::to_int(&a[1]))
                .into_php(),
            (Self::EncryptedFields(factory), "getEncryptedFieldsMap") => {
                EncryptedFieldsMapGenerator::new(&*factory.0)
                    .get_encrypted_fields_map()
                    .into_php()
            }
            (Self::EncryptedFields(factory), "getEncryptedFieldsForClass") => {
                EncryptedFieldsMapGenerator::new(&*factory.0)
                    .get_encrypted_fields_for_class(&text(&a[0]))
                    .into_php()
            }
            (Self::Listener(listener), "addResolveTargetDocument") => argument(a, 2)
                .map(|mapping| {
                    listener.add_resolve_target_document(&text(&a[0]), &text(&a[1]), mapping);
                })
                .into_php(),
            (Self::Listener(_), "getSubscribedEvents") => Ok(array![
                event::LOAD_CLASS_METADATA,
                event::ON_CLASS_METADATA_NOT_FOUND
            ]),
            (Self::Listener(listener), "loadClassMetadata" | "onClassMetadataNotFound") => {
                match native::<Event>(&a[0]).unwrap() {
                    Event::LoadClassMetadata(event) => listener.load_class_metadata(event),
                    Event::OnClassMetadataNotFound(event) => {
                        listener.on_class_metadata_not_found(event)
                    }
                    other => panic!("{other:?}"),
                }
                .into_php()
            }
            _ => return None,
        })
    }
}

/// An identifier generator that a test makes.
#[derive(Debug, Clone)]
pub struct GeneratorHandle {
    class: String,
    options: Arc<Mutex<Vec<(String, Value)>>>,
}

impl GeneratorHandle {
    /// The generator of the library.
    pub fn generator(&self) -> R<Arc<dyn IdGenerator>> {
        let options = self.options.lock().unwrap();
        fn with(
            mut generator: impl IdGenerator + 'static,
            options: &[(String, Value)],
        ) -> R<Arc<dyn IdGenerator>> {
            for (name, value) in options {
                assert!(generator.set_option(name, value)?);
            }
            Ok(Arc::new(generator))
        }
        match self.class.as_str() {
            IncrementGenerator::CLASS => with(IncrementGenerator::default(), &options),
            UuidGenerator::CLASS => with(UuidGenerator::default(), &options),
            _ => with(ObjectIdGenerator, &options),
        }
    }
}

impl Native for GeneratorHandle {
    fn class_name(&self) -> String {
        self.class.clone()
    }

    fn parents(&self) -> &'static [&'static str] {
        &["Doctrine\\ODM\\MongoDB\\Id\\IdGenerator"]
    }

    fn call(&self, _: &Value, name: &str, a: &[Value]) -> Option<R> {
        if let Some(option) = name.strip_prefix("set") {
            self.options
                .lock()
                .unwrap()
                .push((option.to_owned(), a[0].clone()));
            return Some(Ok(Value::Null));
        }
        let generator = match self.generator() {
            Ok(generator) => generator,
            Err(thrown) => return Some(Err(thrown)),
        };
        generator_method(&generator, name, a)
    }
}

/// A generator of `unserialize()`.
pub fn unserialized_generator(class: &str, properties: &PhpArray) -> Option<R> {
    if ![
        IncrementGenerator::CLASS,
        UuidGenerator::CLASS,
        ObjectIdGenerator::CLASS,
    ]
    .contains(&class)
    {
        return None;
    }
    let options = properties
        .iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(name, value)| {
            let name = text(&name.to_value());
            (name.rsplit('\0').next().unwrap().to_owned(), value.clone())
        })
        .collect();
    let handle = GeneratorHandle {
        class: class.to_owned(),
        options: Arc::new(Mutex::new(options)),
    };
    Some(
        handle
            .generator()
            .map(|generator| Value::new_object(GeneratorObject(generator))),
    )
}

/// `$generator->$name(...$arguments)`.
fn generator_method(generator: &Arc<dyn IdGenerator>, name: &str, a: &[Value]) -> Option<R> {
    let any: &dyn std::any::Any = &**generator;
    if let Some(uuid) = any.downcast_ref::<UuidGenerator>() {
        match name {
            "getSalt" => return Some(uuid.get_salt().into_php()),
            "isValid" => return Some(uuid.is_valid(&text(&a[0])).into_php()),
            "generateV4" => return Some(uuid.generate_v4().into_php()),
            "generateV5" => return Some(uuid.generate_v5(&text(&a[0]), &text(&a[1])).into_php()),
            _ => {}
        }
    }
    (name == "generate").then(|| {
        let dm = native::<Arc<DocumentManager>>(&a[0]).unwrap();
        generator.generate(dm, argument(a, 1)?)
    })
}

/// A repository factory of a test: its `getRepository()` is called, and a
/// `DocumentRepository` stands in for the answer of a mock.
struct DeclaredRepositoryFactory(Value);

impl RepositoryFactory for DeclaredRepositoryFactory {
    fn get_repository(
        &self,
        dm: &Arc<DocumentManager>,
        document_name: &str,
    ) -> R<Arc<DocumentRepository>> {
        let repository = self
            .0
            .call("getRepository", &[dm.into_php()?, document_name.to_value()])?;
        if let Value::Object(repository) = &repository
            && let Some(repository) = repository.downcast_ref::<RepositoryObject>()
        {
            return Ok(repository.0.clone());
        }
        let class = dm.get_class_metadata(document_name)?;
        Ok(Arc::new(DocumentRepository::new(dm, class)))
    }
}

/// `$factory` of `setRepositoryFactory()`.
pub fn repository_factory(factory: &Value) -> Arc<dyn RepositoryFactory> {
    if factory.class() == "Doctrine\\ODM\\MongoDB\\Repository\\DefaultRepositoryFactory" {
        return Arc::new(DefaultRepositoryFactory::new());
    }
    Arc::new(DeclaredRepositoryFactory(factory.clone()))
}

/// A callback on the original of a proxy.
fn dm_of(value: &Value) -> Arc<DocumentManager> {
    if let Some(unit) = native::<UnitOfWorkHandle>(value) {
        return unit.0.clone();
    }
    native::<Arc<DocumentManager>>(value).unwrap().clone()
}

fn metadata(value: &Value) -> Arc<ClassMetadata> {
    native::<Arc<ClassMetadata>>(value).unwrap().clone()
}

/// A `HydratingIterator`, which has no `toArray()` upstream.
struct Hydrating(HydratingIterator);

impl PhpIterator for Hydrating {
    fn rewind(&mut self) -> R<()> {
        self.0.rewind()
    }

    fn valid(&mut self) -> R<bool> {
        self.0.valid()
    }

    fn current(&mut self) -> R {
        self.0.current()
    }

    fn key(&mut self) -> R {
        self.0.key()
    }

    fn next(&mut self) -> R<()> {
        self.0.next()
    }
}

impl ResultIterator for Hydrating {
    fn to_array(&mut self) -> R<PhpArray> {
        let mut elements = PhpArray::new();
        self.rewind()?;
        while self.valid()? {
            let value = self.current()?;
            elements.insert(super::key(&self.key()?), value);
            self.next()?;
        }
        Ok(elements)
    }

    fn class(&self) -> &'static str {
        "Doctrine\\ODM\\MongoDB\\Iterator\\HydratingIterator"
    }
}

/// `new \ReflectionProperty($persister, 'collection')`.
#[derive(Debug)]
struct PersisterCollection;

impl PhpObject for PersisterCollection {
    fn class(&self) -> &'static str {
        "ReflectionProperty"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, a: &[Value]) -> Option<R> {
        (name == "setValue").then(|| {
            let persister = native::<Arc<DocumentPersister>>(&a[0]).unwrap();
            persister.set_collection(child_classes::collection(&a[1])?.unwrap());
            Ok(Value::Null)
        })
    }
}

/// A `ReflectionMethod`, a `ReflectionObject` or its `ReflectionProperty`,
/// for the private parts of the library that upstream's tests look at, and
/// the `ReflectionClass` of a document.
#[derive(Debug)]
struct Reflection {
    class: String,
    name: String,
}

impl PhpObject for Reflection {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, a: &[Value]) -> Option<R> {
        Some(match name {
            "invoke" => a[0].call(&self.name, &a[1..]),
            "getProperty" => Ok(Value::new_object(Self {
                class: "ReflectionProperty".to_owned(),
                name: text(&a[0]),
            })),
            "getValue" => a[0].get(&self.name),
            "markLazyObjectAsInitialized" => {
                let document = a[0].object().downcast_ref::<DocumentObject>().unwrap();
                document.mark_lazy_object_as_initialized();
                Ok(Value::Null)
            }
            _ => return None,
        })
    }
}

/// `$metadata->getReflectionClass()`.
pub fn reflection_class(class: &str) -> Value {
    Value::new_object(Reflection {
        class: "ReflectionClass".to_owned(),
        name: class.to_owned(),
    })
}

/// A private property of the unit of work: a number, or an array of which
/// only the length is known.
pub fn unit_of_work_property(unit: &UnitOfWork, name: &str) -> Option<Value> {
    let shown = format!("{unit:?}");
    let snake: String = name
        .chars()
        .flat_map(|letter| {
            let break_before = letter.is_ascii_uppercase().then_some('_');
            break_before
                .into_iter()
                .chain([letter.to_ascii_lowercase()])
        })
        .collect();
    let (_, rest) = shown.split_once(&format!(" {snake}: "))?;
    let number = rest.split([',', ' ']).next()?.parse::<usize>().ok()?;
    Some(if name == "commitsInProgress" {
        Value::Int(i64::try_from(number).unwrap())
    } else {
        Value::Array(PhpArray::list(vec![Value::Null; number]))
    })
}

/// `DateTimeZone`.
#[derive(Debug)]
struct Zone(PhpArray);

impl PhpObject for Zone {
    fn class(&self) -> &'static str {
        "DateTimeZone"
    }

    fn properties(&self) -> PhpArray {
        self.0.clone()
    }

    fn call_method(&self, name: &str, _: &[Value]) -> Option<R> {
        (name == "getName").then(|| Ok(self.0.get(&Key::from("name")).cloned().unwrap_or_default()))
    }
}

/// `new DateTimeZone($name)`.
pub fn zone(name: Value) -> Value {
    Value::new_object(Zone(PhpArray::from_iter([("name", name)])))
}

/// `new $class(...$arguments)`.
pub fn new(class: &str, a: &[Value]) -> Option<R> {
    if class == "ArrayIterator" {
        let elements = a.first().map_or_else(|| Ok(Vec::new()), Php::each);
        return Some(elements.and_then(|elements| Iter::new(elements, false, None).into_php()));
    }
    if let Some(object) = super::console::new(class, a) {
        return Some(object);
    }
    if class == "Doctrine\\Persistence\\Mapping\\Driver\\ClassNames" {
        let names = PhpArray::from_iter([("classNames", a[0].clone())]);
        return Some(Ok(Value::new_object(GenericObject::new(class, names))));
    }
    if let Some(constraint) = super::assertions::new_constraint(class, a) {
        return Some(constraint);
    }
    if class == "MongoDB\\Model\\IndexInfo" {
        return Some(
            argument(a, 0)
                .map(IndexInfo::new)
                .and_then(IntoPhp::into_php),
        );
    }
    if class == "MongoDB\\Model\\CollectionInfo" {
        return Some(
            argument(a, 0)
                .map(CollectionInfo::new)
                .and_then(IntoPhp::into_php),
        );
    }
    if class == "ReflectionProperty"
        && native::<Arc<DocumentPersister>>(&a[0]).is_some()
        && text(&a[1]) == "collection"
    {
        return Some(Ok(Value::new_object(PersisterCollection)));
    }
    if class == "ReflectionMethod" || class == "ReflectionObject" {
        return Some(Ok(Value::new_object(Reflection {
            class: class.to_owned(),
            name: a.get(1).map(text).unwrap_or_default(),
        })));
    }
    if class == "MongoDB\\Driver\\Manager" {
        let none = PhpArray::new();
        return Some(Manager::new(None, &none).map(Manager::object));
    }
    if class == "MongoDB\\Builder\\Pipeline" {
        return Some(Pipeline::new(&PhpArray::list(a.iter().cloned())));
    }
    if class.starts_with("PersistentCollections\\") && class.ends_with("Persistent") {
        let dm = Arc::downgrade(&dm_of(&a[1]));
        let collection = PersistentCollection::with_class(class, a[0].object().clone(), dm);
        return Some(Ok(Value::Object(collection)));
    }
    let name = class.strip_prefix(ODM)?;
    Some(match name {
        "Id\\IncrementGenerator"
        | "Id\\UuidGenerator"
        | "Id\\ObjectIdGenerator"
        | "Id\\AutoGenerator" => GeneratorHandle {
            class: class.to_owned(),
            options: Arc::default(),
        }
        .into_php(),
        "Repository\\DefaultRepositoryFactory" => Ok(Value::new_object(GenericObject::new(
            class,
            PhpArray::new(),
        ))),
        "PersistentCollection\\DefaultPersistentCollectionFactory" => {
            PartHandle::Collections(Arc::new(DefaultPersistentCollectionFactory)).into_php()
        }
        "PersistentCollection\\DefaultPersistentCollectionGenerator" => {
            PartHandle::CollectionClasses(Arc::new(DefaultPersistentCollectionGenerator::new(
                &text(&a[0]),
                &text(&a[1]),
            )))
            .into_php()
        }
        "Utility\\EncryptedFieldsMapGenerator" => {
            PartHandle::EncryptedFields(encrypted_factory(&a[0])).into_php()
        }
        "Tools\\ResolveTargetDocumentListener" => PartHandle::Listener(Arc::default()).into_php(),
        "Persisters\\PersistenceBuilder" => PersistenceBuilder::new(&dm_of(&a[0])).into_php(),
        "Persisters\\CollectionPersister" => CollectionPersister::new(&dm_of(&a[0])).into_php(),
        "Event\\PreLoadEventArgs" => (|| {
            let event =
                event::PreLoadEventArgs::new(argument(a, 0)?, dm_of(&a[1]), argument(a, 2)?);
            Event::PreLoad(event).into_php()
        })(),
        "Event\\OnClassMetadataNotFoundEventArgs" => Event::OnClassMetadataNotFound(
            event::OnClassMetadataNotFoundEventArgs::new(&text(&a[0]), dm_of(&a[1])),
        )
        .into_php(),
        "Query\\ReferencePrimer" => PrimerHandle(dm_of(&a[0])).into_php(),
        "Iterator\\HydratingIterator" => (|| {
            let hints: Hints = argument(a, 3)?;
            let iterator =
                HydratingIterator::new(php_iterator(&a[0])?, dm_of(&a[1]), metadata(&a[2]), hints)?;
            Ok(ResultIteratorObject::value(Box::new(Hydrating(iterator))))
        })(),
        "Iterator\\PrimingIterator" => (|| {
            let dm = &native::<PrimerHandle>(&a[2]).unwrap().0;
            let primers = a[3]
                .each()?
                .into_iter()
                .map(|(field, function)| {
                    let function = matches!(function, Value::Object(_)).then(|| primer(function));
                    (text(&field), function)
                })
                .collect();
            let iterator = PrimingIterator::new(
                php_iterator(&a[0])?,
                metadata(&a[1]),
                ReferencePrimer::new(dm.clone()),
                primers,
                argument(a, 4)?,
            );
            Ok(ResultIteratorObject::value(Box::new(iterator)))
        })(),
        _ => return None,
    })
}

/// A `ReferencePrimer`.
#[derive(Debug, Clone)]
pub struct PrimerHandle(Arc<DocumentManager>);

impl Native for PrimerHandle {
    fn class_name(&self) -> String {
        "Doctrine\\ODM\\MongoDB\\Query\\ReferencePrimer".to_owned()
    }

    fn call(&self, _: &Value, _: &str, _: &[Value]) -> Option<R> {
        None
    }
}

/// `new UploadOptions()` with its properties.
fn upload_options(value: Option<&Value>) -> R<UploadOptions> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(UploadOptions::default());
    };
    let chunk_size = value.get("chunkSizeBytes")?;
    Ok(UploadOptions {
        id: value.get("id")?,
        chunk_size_bytes: (!chunk_size.is_null()).then(|| ops::to_int(&chunk_size)),
        metadata: value.get("metadata")?.as_object().cloned(),
    })
}

fn resource(value: &Value) -> &Resource {
    match value {
        Value::Resource(resource) => resource,
        other => panic!("{other:?} is not a resource"),
    }
}

/// The methods of a repository that its Rust type does not have by name.
pub fn repository_method(this: &Arc<DocumentRepository>, name: &str, a: &[Value]) -> Option<R> {
    let filename = |index: usize| a.get(index).filter(|name| !name.is_null()).map(super::text);
    Some((|| match name {
        "getClassMetadata" => {
            let dm = this.get_document_manager()?;
            dm.get_class_metadata(this.get_class_name())?.into_php()
        }
        "getDocumentPersister" => {
            let dm = this.get_document_manager()?;
            dm.get_unit_of_work()
                .get_document_persister(this.get_class_name())
                .into_php()
        }
        "getUnitOfWork" => UnitOfWorkHandle(this.get_document_manager()?).into_php(),
        "openDownloadStream" => this.open_download_stream(&a[0]).into_php(),
        "downloadToStream" => this.download_to_stream(&a[0], resource(&a[1])).into_php(),
        "openUploadStream" => this
            .open_upload_stream(&text(&a[0]), &upload_options(a.get(1))?)
            .into_php(),
        "uploadFromStream" => this
            .upload_from_stream(&text(&a[0]), resource(&a[1]), &upload_options(a.get(2))?)
            .into_php(),
        "uploadFromFile" => this
            .upload_from_file(
                &text(&a[0]),
                filename(1).as_deref(),
                &upload_options(a.get(2))?,
            )
            .into_php(),
        _ => Err(Thrown::new("", "", 0)),
    })())
    .filter(|answer: &R| !matches!(answer, Err(thrown) if thrown.class.is_empty()))
}

/// The methods of a document manager that give parts of the library.
pub fn manager_part(dm: &Arc<DocumentManager>, name: &str) -> Option<R> {
    Some(match name {
        "getHydratorFactory" => PartHandle::Hydrators(dm.clone()).into_php(),
        "getProxyFactory" => PartHandle::Proxies(dm.clone()).into_php(),
        "getClassNameResolver" => PartHandle::ClassNames.into_php(),
        "getFilterCollection" => FiltersHandle(dm.clone()).into_php(),
        _ => return None,
    })
}

/// `modify($modifier)`, for a time of the day (`12:34:56.789000`) or a
/// number of a unit.
fn modify(date: &DateTimeImmutable, modifier: &str) -> DateTimeImmutable {
    if modifier.starts_with(['+', '-']) {
        let (number, unit) = modifier.split_once(' ').unwrap();
        let number: i64 = number.parse().unwrap();
        let seconds = match unit.trim_end_matches('s') {
            "second" => 1,
            "minute" => 60,
            "hour" => 3600,
            "day" => 86400,
            other => panic!("modify() with {other}"),
        };
        return DateTimeImmutable::from_timestamp(
            date.timestamp() + number * seconds,
            date.microsecond(),
            date.timezone(),
        );
    }
    let text = format!("{} {modifier}", date.format("Y-m-d"));
    date_create::date_create(text.as_bytes(), Some(date.timezone()))
        .unwrap()
        .unwrap()
}

/// `$timezone`, as an object.
fn zone_object(zone: &TimeZone) -> Value {
    self::zone(Value::from(zone.name()))
}

/// The methods of `DateTime` and `DateTimeImmutable`.
pub fn date_method(this: &Value, date: &DateTimeImmutable, name: &str, a: &[Value]) -> Option<R> {
    let changed = match name {
        "setTimeZone" => return date_method(this, date, "setTimezone", a),
        "format" => return Some(Ok(Value::from(date.format(&text(&a[0]))))),
        "getTimestamp" => return Some(Ok(Value::Int(date.timestamp()))),
        "getOffset" => return Some(Ok(Value::Int(date.offset().into()))),
        "getTimezone" => return Some(Ok(zone_object(&date.timezone()))),
        "modify" => modify(date, &text(&a[0])),
        "setTimestamp" => DateTimeImmutable::from_timestamp(ops::to_int(&a[0]), 0, date.timezone()),
        "setTimezone" => {
            let name = text(&a[0].get("name").unwrap());
            date.set_timezone(TimeZone::identifier(&name).unwrap())
        }
        _ => return None,
    };
    Some(Ok(match this.object().downcast_ref::<DateTime>() {
        Some(mutable) => {
            mutable.set(changed);
            this.clone()
        }
        None => changed.object(),
    }))
}

/// The methods of a persistent collection that need the library's types.
pub fn persistent_collection(this: &PersistentCollection, name: &str, a: &[Value]) -> Option<R> {
    Some(match name {
        "getHints" => Ok(Value::Array(this.get_hints().to_array())),
        "setHints" => argument(a, 0).map(|hints| this.set_hints(hints)).into_php(),
        "setDocumentManager" => {
            this.set_document_manager(&dm_of(&a[0]));
            Ok(Value::Null)
        }
        "getTypeClass" => this.get_type_class().into_php(),
        _ => return None,
    })
}

/// The methods of a generator of the metadata.
pub fn generator(object: &GeneratorObject, name: &str, a: &[Value]) -> Option<R> {
    generator_method(&object.0, name, a)
}

/// `DateType::getDateTime($value)`.
pub fn get_date_time(class: &str, value: &Value) -> Option<R> {
    match class {
        "Doctrine\\ODM\\MongoDB\\Types\\DateType" => Some(DateType::get_date_time(value)),
        "Doctrine\\ODM\\MongoDB\\Types\\DateImmutableType" => {
            Some(DateImmutableType::get_date_time(value))
        }
        _ => None,
    }
}

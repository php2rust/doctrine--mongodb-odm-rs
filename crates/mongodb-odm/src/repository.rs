//! `Doctrine\ODM\MongoDB\Repository\DocumentRepository` and the
//! repository factories.
//!
//! A repository class other than `DocumentRepository` must be a class
//! registered with `php_reflection` that extends it; its repository is a
//! [`DocumentRepository`] reporting that class name (`getClassName()` of
//! the repository object). The methods that such a class adds are those that
//! `object::register_method()` got; their `$this` is a [`RepositoryObject`].
//!
//! Upstream: doctrine/mongodb-odm src/Repository/DocumentRepository.php src/Repository/RepositoryFactory.php src/Repository/AbstractRepositoryFactory.php src/Repository/DefaultRepositoryFactory.php src/Repository/ViewRepository.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::fmt;
use std::sync::{Arc, Mutex, Weak};

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_collections::expr::ExpressionVisitor;
use php2rs_doctrine_collections::{ArrayCollection, Criteria};
use php2rs_doctrine_persistence::{ObjectRepository, php_reflection};

use crate::document_manager::DocumentManager;
use crate::iterator::ResultIterator;
use crate::mapping::class_metadata::ClassMetadata;
use crate::mapping::mapping_exception;
use crate::object::{self, Call};
use crate::persisters::document_persister::DocumentPersister;
use crate::poison::IgnorePoison;
use crate::query::{Builder, QueryExpressionVisitor, expression_query};
use crate::unit_of_work::Hints;
use crate::{aggregation, lock_mode, mongodb_exception, util};

mod grid_fs;

pub use grid_fs::UploadOptions;

/// `DocumentRepository`.
pub struct DocumentRepository {
    dm: Weak<DocumentManager>,
    class: Arc<ClassMetadata>,
    repository_class: String,
}

impl fmt::Debug for DocumentRepository {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentRepository")
            .field("document_name", &self.class.name())
            .field("repository_class", &self.repository_class)
            .finish_non_exhaustive()
    }
}

impl DocumentRepository {
    /// The PHP class.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";

    /// `ObjectRepository`, which a repository class must implement.
    pub const OBJECT_REPOSITORY: &'static str = "Doctrine\\Persistence\\ObjectRepository";

    /// `new DocumentRepository($dm, $uow, $classMetadata)`.
    pub fn new(dm: &Arc<DocumentManager>, class: Arc<ClassMetadata>) -> Self {
        Self::with_class(dm, class, Self::CLASS.to_owned())
    }

    /// A repository of the class `repository_class` (one extending
    /// `DocumentRepository`).
    pub fn with_class(
        dm: &Arc<DocumentManager>,
        class: Arc<ClassMetadata>,
        repository_class: String,
    ) -> Self {
        Self {
            dm: Arc::downgrade(dm),
            class,
            repository_class,
        }
    }

    /// `Configuration::setDefaultDocumentRepositoryClassName()`'s check:
    /// the class must implement `ObjectRepository` (here: be
    /// `DocumentRepository` or a registered class extending it).
    pub fn check_class(class_name: &str) -> Result<(), Thrown> {
        if class_name.eq_ignore_ascii_case(Self::CLASS) {
            return Ok(());
        }
        if !php_reflection::class_exists(class_name) {
            return Err(Thrown::new(
                "ReflectionException",
                format!("Class \"{class_name}\" does not exist"),
                -1,
            ));
        }
        if php_reflection::is_a(class_name, Self::CLASS)
            || php_reflection::is_a(class_name, Self::OBJECT_REPOSITORY)
        {
            return Ok(());
        }
        Err(mongodb_exception::invalid_document_repository(class_name))
    }

    /// `ViewRepository`, which the repository class of a view must
    /// implement: its method `createViewAggregation($builder)` adds the
    /// stages of the view to the builder.
    pub const VIEW_REPOSITORY: &'static str = "Doctrine\\ODM\\MongoDB\\Repository\\ViewRepository";

    /// `DefaultGridFSRepository`.
    pub const DEFAULT_GRID_FS_CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Repository\\DefaultGridFSRepository";

    /// `GridFSRepository`, which the repository class of a file must
    /// implement.
    pub const GRID_FS_REPOSITORY: &'static str =
        "Doctrine\\ODM\\MongoDB\\Repository\\GridFSRepository";

    /// `Configuration::setDefaultGridFSRepositoryClassName()`'s check: the
    /// class must implement `GridFSRepository`.
    ///
    /// # Errors
    ///
    /// `ReflectionException` for a class that is not declared;
    /// `MongoDBException` for another class.
    pub fn check_grid_fs_class(class_name: &str) -> Result<(), Thrown> {
        if class_name.eq_ignore_ascii_case(Self::DEFAULT_GRID_FS_CLASS) {
            return Ok(());
        }
        if !php_reflection::class_exists(class_name)
            && !class_name.eq_ignore_ascii_case(Self::CLASS)
        {
            return Err(php_reflection::class_does_not_exist(class_name));
        }
        if php_reflection::is_a(class_name, Self::DEFAULT_GRID_FS_CLASS)
            || php_reflection::is_a(class_name, Self::GRID_FS_REPOSITORY)
        {
            return Ok(());
        }
        Err(mongodb_exception::invalid_grid_fs_repository(class_name))
    }

    /// The repository's class (`$repository::class`).
    pub fn repository_class(&self) -> &str {
        &self.repository_class
    }

    fn dm(&self) -> Result<Arc<DocumentManager>, Thrown> {
        self.dm
            .upgrade()
            .ok_or_else(mongodb_exception::document_manager_closed)
    }

    /// `getDocumentPersister()`.
    fn get_document_persister(&self) -> Result<Arc<DocumentPersister>, Thrown> {
        self.dm()?
            .get_unit_of_work()
            .get_document_persister(self.class.name())
    }

    /// `getDocumentName()`.
    pub fn get_document_name(&self) -> &str {
        self.class.name()
    }

    /// `getDocumentManager()`.
    pub fn get_document_manager(&self) -> Result<Arc<DocumentManager>, Thrown> {
        self.dm()
    }

    /// `getClassMetadata()`.
    pub const fn get_class_metadata(&self) -> &Arc<ClassMetadata> {
        &self.class
    }

    /// `clear()` (deprecated upstream): clears the documents of the root
    /// class.
    pub fn clear(&self) -> Result<(), Thrown> {
        let root = self.class.read().root_document_name.clone();
        self.dm()?.clear_class(Some(&root))
    }

    /// `createQueryBuilder()`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` when the document manager is gone.
    pub fn create_query_builder(&self) -> Result<Builder, Thrown> {
        Ok(Builder::new(&self.dm()?, self.class.name()))
    }

    /// `createAggregationBuilder()`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` when the document manager is gone.
    pub fn create_aggregation_builder(&self) -> Result<aggregation::Builder, Thrown> {
        self.dm()?.create_aggregation_builder(self.class.name())
    }

    /// `find($id)`.
    ///
    /// # Errors
    ///
    /// What the query throws.
    pub fn find(&self, id: &Value) -> Result<Option<Object>, Thrown> {
        self.find_with_lock(id, lock_mode::NONE, None)
    }

    /// `find($id, $lockMode, $lockVersion)`.
    ///
    /// # Errors
    ///
    /// `LockException` when the document has another version or is locked;
    /// what the query throws.
    pub fn find_with_lock(
        &self,
        id: &Value,
        lock_mode: i64,
        lock_version: Option<&Value>,
    ) -> Result<Option<Object>, Thrown> {
        let mut id = id.clone();
        if id.is_null() {
            return Ok(None);
        }
        if let Value::Array(array) = &id
            && let Some(identifier) = self.class.identifier()
            && util::isset(array, &identifier)
        {
            id = util::get(array, &identifier);
        }
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        if let Some(document) = uow.try_get_by_id(&id, &self.class)? {
            if lock_mode != lock_mode::NONE {
                dm.lock(&document, lock_mode, lock_version)?;
            }
            return Ok(Some(document));
        }
        if lock_mode == lock_mode::OPTIMISTIC && !self.class.read().is_versioned {
            return Err(mongodb_exception::not_versioned(self.class.name()));
        }
        let mut criteria = PhpArray::new();
        criteria.insert("_id", id);
        let document = self.get_document_persister()?.load(
            &Value::Array(criteria),
            None,
            &Hints::default(),
            None,
        )?;
        if lock_mode == lock_mode::OPTIMISTIC
            && let Some(document) = &document
        {
            uow.lock_document(document, lock_mode, lock_version)?;
        }
        Ok(document)
    }

    /// `matching($criteria)`.
    ///
    /// # Errors
    ///
    /// For criteria that MongoDB has no operator for; what the query throws.
    pub fn matching(&self, criteria: &Criteria) -> Result<ArrayCollection, Thrown> {
        let mut builder = self.create_query_builder()?;
        if let Some(expression) = criteria.get_where_expression() {
            let source = self.create_query_builder()?;
            let expr = QueryExpressionVisitor::new(&source).dispatch(expression)?;
            if let Some(query) = expression_query(&expr) {
                builder.set_query_array(query?);
            }
        }
        if let Some(limit) = criteria.get_max_results() {
            builder.limit(limit);
        }
        if let Some(skip) = criteria.get_first_result() {
            builder.skip(skip);
        }
        for (field, order) in criteria.get_orderings() {
            builder.sort_direction(&field, order);
        }
        Ok(ArrayCollection::new(builder.get_query()?.to_array()?))
    }

    /// `$repository->$name(...$arguments)`: a method that the repository
    /// class adds.
    ///
    /// # Errors
    ///
    /// What the method throws; `Error` for a method that does not exist.
    pub fn call(self: &Arc<Self>, name: &str, arguments: &[Value]) -> Result<Value, Thrown> {
        let this: Object = Arc::new(RepositoryObject(Arc::clone(self)));
        object::invoke(&this, name, Call::with(arguments))
    }

    /// `findAll()`.
    pub fn find_all(&self) -> Result<Vec<Object>, Thrown> {
        self.find_by(&PhpArray::new(), None, None, None)
    }

    /// `findBy($criteria, $orderBy, $limit, $offset)`.
    pub fn find_by(
        &self,
        criteria: &PhpArray,
        order_by: Option<&PhpArray>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<Object>, Thrown> {
        self.get_document_persister()?
            .load_all(criteria, order_by, limit, offset)?
            .to_objects()
    }

    /// `findOneBy($criteria, $sort)`.
    pub fn find_one_by(
        &self,
        criteria: &PhpArray,
        sort: Option<&PhpArray>,
    ) -> Result<Option<Object>, Thrown> {
        self.get_document_persister()?.load(
            &Value::Array(criteria.clone()),
            None,
            &Hints::default(),
            sort,
        )
    }

    /// `getClassName()`.
    pub fn get_class_name(&self) -> &str {
        self.class.name()
    }
}

/// A repository as a PHP object.
#[derive(Debug, Clone)]
pub struct RepositoryObject(pub Arc<DocumentRepository>);

impl PhpObject for RepositoryObject {
    fn class(&self) -> &str {
        self.0.repository_class()
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        php_reflection::is_a(self.class(), class)
            || [
                self.class(),
                DocumentRepository::CLASS,
                DocumentRepository::OBJECT_REPOSITORY,
            ]
            .iter()
            .any(|known| known.eq_ignore_ascii_case(class))
    }
}

impl ObjectRepository for DocumentRepository {
    fn find(&self, id: &Value) -> Result<Option<Object>, Thrown> {
        Self::find(self, id)
    }

    fn find_all(&self) -> Result<Vec<Object>, Thrown> {
        Self::find_all(self)
    }

    fn find_by(
        &self,
        criteria: &PhpArray,
        order_by: Option<&PhpArray>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<Object>, Thrown> {
        Self::find_by(self, criteria, order_by, limit, offset)
    }

    fn find_one_by(&self, criteria: &PhpArray) -> Result<Option<Object>, Thrown> {
        Self::find_one_by(self, criteria, None)
    }

    fn get_class_name(&self) -> String {
        self.class.name().to_owned()
    }
}

/// `RepositoryFactory`: gives the repository of a document class
/// (`Configuration::setRepositoryFactory()`).
pub trait RepositoryFactory: Send + Sync {
    /// `getRepository($documentManager, $documentName)`.
    fn get_repository(
        &self,
        document_manager: &Arc<DocumentManager>,
        document_name: &str,
    ) -> Result<Arc<DocumentRepository>, Thrown>;
}

/// A repository, with the class and the document manager it is for.
type Created = (String, Weak<DocumentManager>, Arc<DocumentRepository>);

/// `AbstractRepositoryFactory`: the repositories it created, one for each
/// class and document manager.
#[derive(Debug, Default)]
pub struct AbstractRepositoryFactory {
    repositories: Mutex<Vec<Created>>,
}

impl AbstractRepositoryFactory {
    /// `getRepository($documentManager, $documentName)`, with the
    /// subclass's `instantiateRepository($repositoryClassName,
    /// $documentManager, $metadata)`.
    pub fn get_repository(
        &self,
        document_manager: &Arc<DocumentManager>,
        document_name: &str,
        instantiate_repository: impl FnOnce(
            &str,
            &Arc<DocumentManager>,
            Arc<ClassMetadata>,
        ) -> Result<Arc<DocumentRepository>, Thrown>,
    ) -> Result<Arc<DocumentRepository>, Thrown> {
        let metadata = document_manager.get_class_metadata(document_name)?;
        let name = metadata.name().to_owned();
        let this = Arc::downgrade(document_manager);
        if let Some(repository) = self.known(&name, &this) {
            return Ok(repository);
        }
        let repository_class = repository_class_name(document_manager, &metadata, document_name)?;
        let repository = instantiate_repository(&repository_class, document_manager, metadata)?;
        self.repositories
            .lock()
            .ignore_poison()
            .push((name, this, Arc::clone(&repository)));
        Ok(repository)
    }

    /// `$this->repositoryList[$hashKey]`.
    fn known(&self, name: &str, dm: &Weak<DocumentManager>) -> Option<Arc<DocumentRepository>> {
        self.repositories
            .lock()
            .ignore_poison()
            .iter()
            .find(|(class, manager, _)| class == name && manager.ptr_eq(dm))
            .map(|(.., repository)| Arc::clone(repository))
    }
}

/// `DefaultRepositoryFactory`: makes the repository objects.
#[derive(Debug, Default)]
pub struct DefaultRepositoryFactory {
    parent: AbstractRepositoryFactory,
}

impl DefaultRepositoryFactory {
    /// `new DefaultRepositoryFactory()`.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RepositoryFactory for DefaultRepositoryFactory {
    fn get_repository(
        &self,
        document_manager: &Arc<DocumentManager>,
        document_name: &str,
    ) -> Result<Arc<DocumentRepository>, Thrown> {
        self.parent
            .get_repository(document_manager, document_name, |class, dm, metadata| {
                Ok(Arc::new(DocumentRepository::with_class(
                    dm,
                    metadata,
                    class.to_owned(),
                )))
            })
    }
}

/// The class `AbstractRepositoryFactory::createRepository()` instantiates.
fn repository_class_name(
    dm: &DocumentManager,
    metadata: &ClassMetadata,
    document_name: &str,
) -> Result<String, Thrown> {
    let (custom, embedded, view, file) = {
        let info = metadata.read();
        (
            info.custom_repository_class_name
                .clone()
                .filter(|c| !c.is_empty()),
            info.is_embedded_document,
            info.is_view,
            info.is_file,
        )
    };
    let repository_class = custom.unwrap_or_else(|| {
        let configuration = dm.get_configuration();
        if file {
            configuration.get_default_grid_fs_repository_class_name()
        } else {
            configuration.get_default_document_repository_class_name()
        }
        .to_owned()
    });
    let is = |class: &str| {
        repository_class.eq_ignore_ascii_case(class)
            || php_reflection::is_a(&repository_class, class)
    };
    let required = if file {
        DocumentRepository::GRID_FS_REPOSITORY
    } else if view {
        DocumentRepository::VIEW_REPOSITORY
    } else if embedded {
        return Err(mongodb_exception::cannot_create_repository(document_name));
    } else {
        DocumentRepository::CLASS
    };
    let default_file = file && is(DocumentRepository::DEFAULT_GRID_FS_CLASS);
    if !default_file && !is(required) {
        return Err(mapping_exception::invalid_repository_class(
            document_name,
            &repository_class,
            required,
        ));
    }
    Ok(repository_class)
}

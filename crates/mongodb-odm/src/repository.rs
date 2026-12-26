//! `Doctrine\ODM\MongoDB\Repository\DocumentRepository` and the
//! repository factories.
//!
//! A repository class other than `DocumentRepository` must be a class
//! registered with `php_reflection` that extends it; its repository is a
//! [`DocumentRepository`] reporting that class name (`getClassName()` of
//! the repository object). Query builders, aggregation builders and
//! `matching()` are not ported.
//!
//! Upstream: doctrine/mongodb-odm src/Repository/DocumentRepository.php src/Repository/RepositoryFactory.php src/Repository/AbstractRepositoryFactory.php src/Repository/DefaultRepositoryFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager and metadata are shared"
)]

use std::fmt;
use std::sync::{Arc, Mutex, Weak};

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::{ObjectRepository, php_reflection};

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::ClassMetadata;
use crate::mapping::mapping_exception;
use crate::persisters::document_persister::DocumentPersister;
use crate::poison::IgnorePoison;
use crate::unit_of_work::Hints;
use crate::{mongodb_exception, util};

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
    fn get_document_persister(&self) -> Result<DocumentPersister, Thrown> {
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

    /// `find($id)`.
    pub fn find(&self, id: &Value) -> Result<Option<Object>, Thrown> {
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
        if let Some(document) = dm.get_unit_of_work().try_get_by_id(&id, &self.class)? {
            return Ok(Some(document));
        }
        let mut criteria = PhpArray::new();
        criteria.insert("_id", id);
        self.get_document_persister()?
            .load(&Value::Array(criteria), None, Hints::default(), None)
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
            .load_all(criteria, order_by, limit, offset)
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
            Hints::default(),
            sort,
        )
    }

    /// `getClassName()`.
    pub fn get_class_name(&self) -> &str {
        self.class.name()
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
    let (custom, embedded, view) = {
        let info = metadata.read();
        (
            info.custom_repository_class_name
                .clone()
                .filter(|c| !c.is_empty()),
            info.is_embedded_document,
            info.is_view,
        )
    };
    let repository_class = custom.unwrap_or_else(|| {
        dm.get_configuration()
            .get_default_document_repository_class_name()
            .to_owned()
    });
    if view {
        return Err(mapping_exception::invalid_repository_class(
            document_name,
            &repository_class,
            "Doctrine\\ODM\\MongoDB\\Repository\\ViewRepository",
        ));
    }
    if embedded {
        return Err(mongodb_exception::cannot_create_repository(document_name));
    }
    if !repository_class.eq_ignore_ascii_case(DocumentRepository::CLASS)
        && !php_reflection::is_a(&repository_class, DocumentRepository::CLASS)
    {
        return Err(mapping_exception::invalid_repository_class(
            document_name,
            &repository_class,
            DocumentRepository::CLASS,
        ));
    }
    Ok(repository_class)
}

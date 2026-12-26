//! `Doctrine\ODM\MongoDB\MongoDBException` and its subclasses.
//!
//! `DocumentNotFoundException`, `LockException` and `HydratorException`,
//! as `Thrown` values with upstream's messages; plus the registration of
//! the ODM's exception classes, so that `instanceof` checks
//! (`php_reflection::thrown_is_a`) see their parents.
//!
//! Upstream: doctrine/mongodb-odm src/MongoDBException.php src/DocumentNotFoundException.php src/LockException.php src/Hydrator/HydratorException.php src/ConfigurationException.php

use std::sync::Once;

use php2rs_compatibility_tools::value::{Object, Thrown, Value, json, ops};
use php2rs_doctrine_persistence::php_reflection::{self, ClassInfo};

/// `Doctrine\ODM\MongoDB\MongoDBException`.
pub const MONGODB_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\MongoDBException";
/// `Doctrine\ODM\MongoDB\DocumentNotFoundException`.
pub const DOCUMENT_NOT_FOUND_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\DocumentNotFoundException";
/// `Doctrine\ODM\MongoDB\LockException`.
pub const LOCK_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\LockException";
/// `Doctrine\ODM\MongoDB\Hydrator\HydratorException`.
pub const HYDRATOR_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Hydrator\\HydratorException";
/// `Doctrine\ODM\MongoDB\ConfigurationException`.
pub const CONFIGURATION_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\ConfigurationException";
/// `Doctrine\ODM\MongoDB\Mapping\MappingException`.
pub const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
/// `Doctrine\ODM\MongoDB\Types\InvalidTypeException`.
pub const INVALID_TYPE_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Types\\InvalidTypeException";

/// The interface that the collections of the documents have.
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";

/// Registers the ODM's exception classes (and PHP's SPL exceptions they
/// extend) with persistence's class table, once,
/// and the interface of the collections.
pub fn register_classes() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for (class, parent) in [
            ("LogicException", "Exception"),
            ("RuntimeException", "Exception"),
            ("InvalidArgumentException", "LogicException"),
            ("UnexpectedValueException", "RuntimeException"),
            (MONGODB_EXCEPTION, "Exception"),
            (DOCUMENT_NOT_FOUND_EXCEPTION, MONGODB_EXCEPTION),
            (LOCK_EXCEPTION, MONGODB_EXCEPTION),
            (HYDRATOR_EXCEPTION, MONGODB_EXCEPTION),
            (CONFIGURATION_EXCEPTION, "Exception"),
            (
                MAPPING_EXCEPTION,
                "Doctrine\\Persistence\\Mapping\\MappingException",
            ),
            (
                "Doctrine\\Persistence\\Mapping\\MappingException",
                "Exception",
            ),
            (INVALID_TYPE_EXCEPTION, "InvalidArgumentException"),
            (
                "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionException",
                MONGODB_EXCEPTION,
            ),
        ] {
            if !php_reflection::class_exists(class) {
                php_reflection::register_class(ClassInfo::class(class).extends(parent));
            }
        }
        if !php_reflection::interface_exists(COLLECTION) {
            php_reflection::register_class(ClassInfo::interface(COLLECTION));
        }
    });
}

/// `new MongoDBException($message)`.
pub(crate) fn new(message: impl Into<String>) -> Thrown {
    Thrown::new(MONGODB_EXCEPTION, message.into(), 0)
}

/// `MongoDBException::detachedDocumentCannotBeRemoved()`.
pub fn detached_document_cannot_be_removed() -> Thrown {
    new("Detached document cannot be removed")
}

/// `MongoDBException::invalidDocumentState()`.
pub fn invalid_document_state(state: i64) -> Thrown {
    new(format!("Invalid document state \"{state}\""))
}

/// `MongoDBException::documentNotMappedToCollection()`.
pub fn document_not_mapped_to_collection(class_name: &str) -> Thrown {
    new(format!(
        "The \"{class_name}\" document is not mapped to a MongoDB database collection."
    ))
}

/// `MongoDBException::documentManagerClosed()`.
pub fn document_manager_closed() -> Thrown {
    new("The DocumentManager is closed.")
}

/// `MongoDBException::cannotPersistMappedSuperclass()`.
pub fn cannot_persist_mapped_superclass(class_name: &str) -> Thrown {
    new(format!(
        "Cannot persist object of class \"{class_name}\" as it is not a persistable document."
    ))
}

/// `MongoDBException::invalidDocumentRepository()`.
pub fn invalid_document_repository(class_name: &str) -> Thrown {
    new(format!(
        "Invalid repository class '{class_name}'. It must be a Doctrine\\Persistence\\ObjectRepository."
    ))
}

/// `MongoDBException::invalidValueForType()`: `expected` lists the types
/// (`'%s or %s'` of all but the last, and the last).
pub fn invalid_value_for_type(type_name: &str, expected: &[&str], got: &Value) -> Thrown {
    let expected = match expected.split_last() {
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
        None => String::new(),
    };
    let got_type = match got {
        Value::Object(object) => object.class().to_owned(),
        Value::Array(_) => "array".to_owned(),
        _ => "scalar".to_owned(),
    };
    new(format!(
        "{type_name} type requires value of type {expected}, {got_type} given"
    ))
}

/// `MongoDBException::commitInProgress()`.
pub fn commit_in_progress() -> Thrown {
    new(
        "There is already a commit operation in progress. Did you call flush from an event listener?",
    )
}

/// `MongoDBException::cannotRefreshDocument()`.
pub fn cannot_refresh_document() -> Thrown {
    new("Failed to fetch current data of document being refreshed. Was it removed in the meantime?")
}

/// `MongoDBException::cannotCreateRepository()`.
pub fn cannot_create_repository(class_name: &str) -> Thrown {
    new(format!(
        "Cannot create repository for class \"{class_name}\"."
    ))
}

/// `MongoDBException::notADocumentClass()`.
pub fn not_a_document_class(class_name: &str) -> Thrown {
    new(format!(
        "The class \"{class_name}\" is not a document class."
    ))
}

/// `DocumentNotFoundException::documentNotFound()`: the identifier as
/// `json_encode()` writes it (`false` when it cannot be encoded).
pub fn document_not_found(class_name: &str, identifier: &Value) -> Thrown {
    let id = json::encode(identifier, 0, 512)
        .ok()
        .and_then(|encoded| encoded.json)
        .unwrap_or_default();
    Thrown::new(
        DOCUMENT_NOT_FOUND_EXCEPTION,
        format!("The \"{class_name}\" document with identifier {id} could not be found."),
        0,
    )
}

/// `LockException::lockFailed()`: the exception has the document in its
/// `document` property (`getDocument()`).
pub fn lock_failed(document: Option<&Object>) -> Thrown {
    lock("A lock failed on a document.", document)
}

fn lock(message: impl Into<String>, document: Option<&Object>) -> Thrown {
    register_classes();
    Thrown::new(LOCK_EXCEPTION, message.into(), 0).with_property(
        "document",
        document.map_or(Value::Null, |document| Value::Object(document.clone())),
    )
}

fn text(value: &Value) -> String {
    ops::to_string(value).map_or_default(|text| text.to_string_lossy().into_owned())
}

/// `LockException::lockFailedVersionMissmatch()`.
pub fn lock_failed_version_missmatch(
    document: &Object,
    expected: &Value,
    actual: &Value,
) -> Thrown {
    lock(
        format!(
            "The optimistic lock failed, version {} was expected, but is actually {}",
            text(expected),
            text(actual)
        ),
        Some(document),
    )
}

/// `LockException::notVersioned()`.
pub fn not_versioned(document_name: &str) -> Thrown {
    lock(format!("Document {document_name} is not versioned."), None)
}

/// `MongoDBException::unknownDocumentNamespace()`.
pub fn unknown_document_namespace(alias: &str) -> Thrown {
    new(format!("Unknown Document namespace alias '{alias}'."))
}

/// `MongoDBException::invalidGridFSRepository()`.
pub fn invalid_grid_fs_repository(class_name: &str) -> Thrown {
    new(format!(
        "Invalid repository class '{class_name}'. It must be a Doctrine\\ODM\\MongoDB\\Repository\\GridFSRepository."
    ))
}

/// `MongoDBException::invalidClassMetadataFactory()`.
pub fn invalid_class_metadata_factory(class_name: &str) -> Thrown {
    new(format!(
        "Invalid class metadata factory class '{class_name}'. It must be a Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactoryInterface."
    ))
}

/// `MongoDBException::shardKeyFieldCannotBeChanged()`.
pub fn shard_key_field_cannot_be_changed(field: &str, class_name: &str) -> Thrown {
    new(format!(
        "Shard key field \"{field}\" in class \"{class_name}\" cannot be changed."
    ))
}

/// `MongoDBException::shardKeyFieldMissing()`.
pub fn shard_key_field_missing(field: &str, class_name: &str) -> Thrown {
    new(format!(
        "Shard key field \"{field}\" in class \"{class_name}\" is missing."
    ))
}

/// `MongoDBException::failedToEnableSharding()`.
pub fn failed_to_enable_sharding(db_name: &str, error_message: &str) -> Thrown {
    new(format!(
        "Failed to enable sharding for database \"{db_name}\". Error from MongoDB: {error_message}"
    ))
}

/// `MongoDBException::failedToEnsureDocumentSharding()`.
pub fn failed_to_ensure_document_sharding(class_name: &str, error_message: &str) -> Thrown {
    new(format!(
        "Failed to ensure sharding for document \"{class_name}\". Error from MongoDB: {error_message}"
    ))
}

/// `MongoDBException::documentBucketOnlyAvailableForGridFSFiles()`.
pub fn document_bucket_only_available_for_grid_fs_files(class_name: &str) -> Thrown {
    new(format!(
        "Cannot fetch document bucket for document \"{class_name}\"."
    ))
}

/// `MongoDBException::cannotPersistGridFSFile()`.
pub fn cannot_persist_grid_fs_file(class_name: &str) -> Thrown {
    new(format!(
        "Cannot persist GridFS file for class \"{class_name}\" through UnitOfWork."
    ))
}

/// `MongoDBException::cannotReadGridFSSourceFile()`.
pub fn cannot_read_grid_fs_source_file(filename: &str) -> Thrown {
    new(format!(
        "Cannot open file \"{filename}\" for uploading to GridFS."
    ))
}

/// `MongoDBException::invalidTypeMap()`.
pub fn invalid_type_map(part: &str, expected_type: &str) -> Thrown {
    new(format!(
        "Invalid typemap provided. Type \"{expected_type}\" is required for \"{part}\"."
    ))
}

/// `MongoDBException::transactionalSessionMismatch()`.
pub fn transactional_session_mismatch() -> Thrown {
    new(
        "The transactional operation cannot be executed because it was started in a different session.",
    )
}

/// `HydratorException::associationItemTypeMismatch()`.
pub fn association_item_type_mismatch(
    class_name: &str,
    field_name: &str,
    key: &str,
    expected_type: &str,
    actual_type: &str,
) -> Thrown {
    Thrown::new(
        HYDRATOR_EXCEPTION,
        format!(
            "Expected association item with key \"{key}\" for field \"{field_name}\" in document of type \"{class_name}\" to be of type \"{expected_type}\", \"{actual_type}\" received."
        ),
        0,
    )
}

/// `HydratorException::associationTypeMismatch()`.
pub fn association_type_mismatch(
    class_name: &str,
    field_name: &str,
    expected_type: &str,
    actual_type: &str,
) -> Thrown {
    Thrown::new(
        HYDRATOR_EXCEPTION,
        format!(
            "Expected association for field \"{field_name}\" in document of type \"{class_name}\" to be of type \"{expected_type}\", \"{actual_type}\" received."
        ),
        0,
    )
}

/// PHP's `\InvalidArgumentException`.
pub fn invalid_argument(message: impl Into<String>) -> Thrown {
    Thrown::new("InvalidArgumentException", message.into(), 0)
}

/// PHP's `\RuntimeException`.
pub fn runtime(message: impl Into<String>) -> Thrown {
    Thrown::new("RuntimeException", message.into(), 0)
}

/// PHP's `\LogicException`.
pub fn logic(message: impl Into<String>) -> Thrown {
    Thrown::new("LogicException", message.into(), 0)
}

/// `LockException::invalidLockFieldType()`.
pub fn invalid_lock_field_type(type_name: &str) -> Thrown {
    register_classes();
    Thrown::new(
        LOCK_EXCEPTION,
        format!("Invalid lock field type {type_name}. Lock field must be int."),
        0,
    )
}

/// `LockException::invalidVersionFieldType()`.
pub fn invalid_version_field_type(type_name: &str) -> Thrown {
    register_classes();
    Thrown::new(
        LOCK_EXCEPTION,
        format!("Type {type_name} does not implement Versionable interface."),
        0,
    )
}

/// `ConfigurationException::noMetadataDriverConfigured()`.
pub fn no_metadata_driver_configured() -> Thrown {
    register_classes();
    Thrown::new(
        CONFIGURATION_EXCEPTION,
        "No metadata driver was configured. Please set a metadata driver implementation in your configuration.",
        0,
    )
}

fn configuration(message: impl Into<String>) -> Thrown {
    register_classes();
    Thrown::new(CONFIGURATION_EXCEPTION, message.into(), 0)
}

/// `ConfigurationException::persistentCollectionDirMissing()`.
pub fn persistent_collection_dir_missing() -> Thrown {
    configuration(
        "Cannot instantiate a PersistentCollectionGenerator. Please set a target directory first!",
    )
}

/// `ConfigurationException::persistentCollectionNamespaceMissing()`.
pub fn persistent_collection_namespace_missing() -> Thrown {
    configuration(
        "Cannot instantiate a PersistentCollectionGenerator. Please set a namespace first!",
    )
}

/// `ConfigurationException::proxyDirMissing()`.
pub fn proxy_dir_missing() -> Thrown {
    configuration("No proxy directory was configured. Please set a target directory first!")
}

/// `ConfigurationException::clientEncryptionOptionsNotSet()`.
pub fn client_encryption_options_not_set() -> Thrown {
    configuration("MongoDB client encryption options are not set in configuration")
}

/// `ConfigurationException::kmsProviderTypeRequired()`.
pub fn kms_provider_type_required() -> Thrown {
    configuration("The KMS provider \"type\" is required")
}

/// `ConfigurationException::kmsProviderTypeMustBeString()`.
pub fn kms_provider_type_must_be_string() -> Thrown {
    configuration("The KMS provider \"type\" must be a non-empty string")
}

/// `ConfigurationException::kmsProvidersOptionMustUseSetter()`.
pub fn kms_providers_option_must_use_setter() -> Thrown {
    configuration(
        "The \"kmsProviders\" encryption option must be set using the \"setKmsProvider()\" method",
    )
}

/// `ConfigurationException::masterKeyRequired()`.
pub fn master_key_required(provider: &str) -> Thrown {
    configuration(format!(
        "The \"masterKey\" configuration is required for the KMS provider \"{provider}\""
    ))
}

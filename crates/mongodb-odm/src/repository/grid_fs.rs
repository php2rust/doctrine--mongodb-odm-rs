//! `DefaultGridFSRepository`: the methods of the repository of a `GridFS`
//! file.
//!
//! Upstream: doctrine/mongodb-odm src/Repository/DefaultGridFSRepository.php src/Repository/GridFSRepository.php src/Repository/UploadOptions.php

use std::path::Path;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::stream::{self, Resource};
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_mongodb_mongodb::gridfs::Bucket;
use php2rs_mongodb_mongodb::gridfs::exception::FILE_NOT_FOUND_EXCEPTION;

use super::DocumentRepository;
use crate::mongodb_exception;

/// `UploadOptions`.
#[derive(Debug, Clone, Default)]
pub struct UploadOptions {
    /// `$id`: the identifier in the database, `null` for a new one.
    pub id: Value,
    /// `$chunkSizeBytes`.
    pub chunk_size_bytes: Option<i64>,
    /// `$metadata`: the embedded document of the file.
    pub metadata: Option<Object>,
}

impl DocumentRepository {
    fn get_document_bucket(&self) -> Result<Bucket, Thrown> {
        self.dm()?.get_document_bucket(self.get_document_name())
    }

    /// The exception for a file that does not exist.
    fn file_error(&self, thrown: Thrown, id: &Value) -> Thrown {
        if thrown.class == FILE_NOT_FOUND_EXCEPTION {
            mongodb_exception::document_not_found(self.get_class_name(), id)
        } else {
            thrown
        }
    }

    /// `openDownloadStream($id)`.
    ///
    /// # Errors
    ///
    /// `DocumentNotFoundException` without the file; `MongoDBException` for
    /// a class that is no file.
    pub fn open_download_stream(&self, id: &Value) -> Result<Resource, Thrown> {
        let database_id = self.class.get_database_identifier_value(id)?;
        self.get_document_bucket()?
            .open_download_stream(&database_id)
            .map_err(|e| self.file_error(e, id))
    }

    /// `downloadToStream($id, $destination)`.
    ///
    /// # Errors
    ///
    /// `DocumentNotFoundException` without the file; `MongoDBException` for
    /// a class that is no file.
    pub fn download_to_stream(&self, id: &Value, destination: &Resource) -> Result<(), Thrown> {
        let database_id = self.class.get_database_identifier_value(id)?;
        self.get_document_bucket()?
            .download_to_stream(&database_id, &Value::Resource(destination.clone()))
            .map_err(|e| self.file_error(e, id))
    }

    /// `openUploadStream($filename, $uploadOptions)`.
    ///
    /// # Errors
    ///
    /// `MongoDBException` for a class that is no file.
    pub fn open_upload_stream(
        &self,
        filename: &str,
        upload_options: &UploadOptions,
    ) -> Result<Resource, Thrown> {
        let options = self.prepare_options(upload_options)?;
        self.get_document_bucket()?
            .open_upload_stream(filename, &options)
    }

    /// `uploadFromStream($filename, $source, $uploadOptions)`: the new file.
    ///
    /// # Errors
    ///
    /// `MongoDBException` for a class that is no file; what the server
    /// refuses.
    pub fn upload_from_stream(
        &self,
        filename: &str,
        source: &Resource,
        upload_options: &UploadOptions,
    ) -> Result<Object, Thrown> {
        let options = self.prepare_options(upload_options)?;
        let id = self.get_document_bucket()?.upload_from_stream(
            filename,
            &Value::Resource(source.clone()),
            &options,
        )?;
        let id = self.class.get_php_identifier_value(&id)?;
        self.dm()?.get_reference(self.get_class_name(), &id)
    }

    /// `uploadFromFile($source, $filename, $uploadOptions)`: the new file,
    /// with the name of the source when no other name is given.
    ///
    /// # Errors
    ///
    /// `MongoDBException` for a source that cannot be read, and as
    /// [`Self::upload_from_stream`].
    pub fn upload_from_file(
        &self,
        source: &str,
        filename: Option<&str>,
        upload_options: &UploadOptions,
    ) -> Result<Object, Thrown> {
        let resource = stream::fopen(source.as_bytes(), b"r")
            .ok()
            .flatten()
            .ok_or_else(|| mongodb_exception::cannot_read_grid_fs_source_file(source))?;
        let base_name = Path::new(source).file_name().unwrap_or_default();
        let base_name = base_name.to_string_lossy();
        let result =
            self.upload_from_stream(filename.unwrap_or(&base_name), &resource, upload_options);
        stream::fclose(&resource)?;
        result
    }

    /// `prepareOptions($uploadOptions)`.
    fn prepare_options(&self, upload_options: &UploadOptions) -> Result<PhpArray, Thrown> {
        let mut options = PhpArray::new();
        if !upload_options.id.is_null() {
            options.insert("_id", upload_options.id.clone());
        }
        let chunk_size_bytes = upload_options
            .chunk_size_bytes
            .filter(|size| *size != 0)
            .or_else(|| self.class.read().get_chunk_size_bytes());
        if let Some(size) = chunk_size_bytes {
            options.insert("chunkSizeBytes", Value::Int(size));
        }
        if let Some(metadata) = &upload_options.metadata {
            let mapping = self
                .class
                .read()
                .get_field_mapping_by_db_field_name("metadata")?
                .clone();
            let metadata = self
                .dm()?
                .get_unit_of_work()
                .get_persistence_builder()?
                .prepare_embedded_document_value(
                    &mapping,
                    &Value::Object(metadata.clone()),
                    true,
                )?;
            options.insert(
                "metadata",
                match metadata {
                    Value::Array(metadata) => StdClass::object(metadata),
                    metadata => metadata,
                },
            );
        }
        Ok(options)
    }
}

//! `Doctrine\ODM\MongoDB\Utility`.
//!
//! Upstream: doctrine/mongodb-odm src/Utility/EncryptedFieldsMapGenerator.php

use std::fmt;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory;

use crate::mapping::class_metadata::ClassMetadata;
use crate::mapping::mapping_exception;
use crate::{mongodb_exception, util};

/// `EncryptedFieldsMapGenerator`: the map of the encrypted fields that
/// `MongoDB` needs, from the metadata.
///
/// The factory can be another one than [`ClassMetadataFactory`], for
/// example one that knows only some of the classes.
///
/// [`ClassMetadataFactory`]: crate::mapping::class_metadata_factory::ClassMetadataFactory
#[derive(Clone, Copy)]
pub struct EncryptedFieldsMapGenerator<'a>(&'a Factory);

/// The factory that the generator asks for the metadata.
type Factory = dyn AbstractClassMetadataFactory<Metadata = ClassMetadata>;

impl fmt::Debug for EncryptedFieldsMapGenerator<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EncryptedFieldsMapGenerator")
            .finish_non_exhaustive()
    }
}

/// The BSON type of a field type.
fn bson_type(field_type: &str) -> Option<&'static str> {
    Some(match field_type {
        "one" | "hash" => "object",
        "many" | "collection" => "array",
        "int" | "integer" => "int",
        "int64" => "long",
        "float" => "double",
        "decimal128" => "decimal",
        "date" | "date_immutable" => "date",
        "timestamp" => "timestamp",
        "object_id" => "objectId",
        "string" => "string",
        "bin" | "bin_bytearray" | "bin_func" | "bin_custom" | "bin_uuid" | "bin_md5"
        | "bin_uuid_rfc4122" => "binData",
        "bool" | "boolean" => "bool",
        _ => return None,
    })
}

impl<'a> EncryptedFieldsMapGenerator<'a> {
    /// `new EncryptedFieldsMapGenerator($classMetadataFactory)`.
    pub const fn new(class_metadata_factory: &'a Factory) -> Self {
        Self(class_metadata_factory)
    }

    /// `getEncryptedFieldsMap()`: the map of every document class that has
    /// encrypted fields.
    ///
    /// # Errors
    ///
    /// For an encrypted root document, and for a type that cannot be
    /// encrypted.
    pub fn get_encrypted_fields_map(&self) -> Result<PhpArray, Thrown> {
        let mut map = PhpArray::new();
        for class in self.0.get_all_metadata()? {
            if !class.read().is_document() {
                continue;
            }
            let fields = self.fields(&class, "", &[])?;
            if !fields.is_empty() {
                let fields = php_array! { "fields" => PhpArray::list(fields) };
                map.insert(Key::from(class.name()), fields.into());
            }
        }
        Ok(map)
    }

    /// `getEncryptedFieldsForClass($className)`.
    ///
    /// # Errors
    ///
    /// For a class that is no document, and as
    /// [`Self::get_encrypted_fields_map`].
    pub fn get_encrypted_fields_for_class(
        &self,
        class_name: &str,
    ) -> Result<Option<PhpArray>, Thrown> {
        let class = self.0.get_metadata_for(class_name)?;
        if !class.read().is_document() {
            return Err(mongodb_exception::not_a_document_class(class_name));
        }
        let fields = self.fields(&class, "", &[])?;
        Ok((!fields.is_empty()).then(|| php_array! { "fields" => PhpArray::list(fields) }))
    }

    /// `createEncryptedFieldsForClass($classMetadata, $parentPath,
    /// $visitedClasses)`.
    fn fields(
        &self,
        class: &ClassMetadata,
        parent_path: &str,
        visited: &[&str],
    ) -> Result<Vec<Value>, Thrown> {
        let info = class.read().clone();
        if info.is_encrypted && !info.is_embedded_document {
            return Err(mapping_exception::root_document_cannot_be_encrypted(
                class.name(),
            ));
        }
        // Prevent infinite recursion due to circular references in the
        // metadata.
        if visited.contains(&class.name()) {
            return Ok(Vec::new());
        }
        let mut fields = Vec::new();
        for (_, mapping) in &info.field_mappings {
            let path = format!(
                "{parent_path}{}",
                util::string(mapping, "name").unwrap_or_default()
            );
            let mut encrypt = Some(util::get(mapping, "encrypt")).filter(|value| !value.is_null());
            if util::get(mapping, "embedded").is_truthy() {
                let target = util::string(mapping, "targetDocument").unwrap_or_default();
                let embedded = self.0.get_metadata_for(&target)?;
                // When the embedded document class is encrypted, the field is
                // encrypted, but none of the embedded fields are encrypted
                // separately.
                if embedded.read().is_encrypted {
                    encrypt.get_or_insert_with(|| PhpArray::new().into());
                } else if encrypt.is_none() {
                    let mut visited = visited.to_vec();
                    visited.push(class.name());
                    fields.extend(self.fields(&embedded, &format!("{path}."), &visited)?);
                }
            }
            let Some(encrypt) = encrypt else { continue };
            let field_type = util::string(mapping, "type").unwrap_or_default();
            let bson_type = bson_type(&field_type).ok_or_else(|| {
                mongodb_exception::logic(format!(
                    "Type \"{field_type}\" is not supported in encrypted fields map."
                ))
            })?;
            let mut field = php_array! {
                "path" => path,
                "bsonType" => bson_type,
                // Generate the key automatically
                "keyId" => Value::Null,
            };
            // When queryType is null, the field is not queryable
            if let Value::Array(encrypt) = &encrypt
                && util::isset(encrypt, "queryType")
            {
                let mut queries: PhpArray = encrypt
                    .iter()
                    .filter(|(_, value)| !value.is_null())
                    .map(|(name, value)| (name.clone(), value.clone()))
                    .collect();
                if let Value::Object(query_type) = util::get(encrypt, "queryType")
                    && let Some(value) = query_type.try_property(b"value")?
                {
                    queries.insert("queryType", value);
                }
                field.insert("queries", queries.into());
            }
            fields.push(Value::Array(field));
        }
        Ok(fields)
    }
}

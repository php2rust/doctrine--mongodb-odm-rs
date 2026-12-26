//! `Doctrine\ODM\MongoDB\Mapping\MappingException`, as `Thrown` values with
//! upstream's messages.
//!
//! Upstream: doctrine/mongodb-odm src/Mapping/MappingException.php

use php2rs_compatibility_tools::value::Thrown;

use crate::mongodb_exception::MAPPING_EXCEPTION;

fn new(message: String) -> Thrown {
    Thrown::new(MAPPING_EXCEPTION, message, 0)
}

/// `MappingException::typeExists()`.
pub fn type_exists(name: &str) -> Thrown {
    new(format!("Type {name} already exists."))
}

/// `MappingException::typeNotFound()`.
pub fn type_not_found(name: &str) -> Thrown {
    new(format!("Type to be overwritten {name} does not exist."))
}

/// `MappingException::mappingNotFound()`.
pub fn mapping_not_found(class_name: &str, field_name: &str) -> Thrown {
    new(format!(
        "No mapping found for field '{field_name}' in class '{class_name}'."
    ))
}

/// `MappingException::mappingNotFoundByDbName()`.
pub fn mapping_not_found_by_db_name(class_name: &str, db_field_name: &str) -> Thrown {
    new(format!(
        "No mapping found for field by DB name '{db_field_name}' in class '{class_name}'."
    ))
}

/// `MappingException::duplicateDatabaseFieldName()`.
pub fn duplicate_database_field_name(
    document: &str,
    offending_field_name: &str,
    database_name: &str,
    original_field_name: &str,
) -> Thrown {
    new(format!(
        "Field \"{offending_field_name}\" in class \"{document}\" is mapped to field \"{database_name}\" in the database, but that name is already in use by field \"{original_field_name}\"."
    ))
}

/// `MappingException::discriminatorFieldConflict()`.
pub fn discriminator_field_conflict(document: &str, field_name: &str) -> Thrown {
    new(format!(
        "Discriminator field \"{field_name}\" in \"{document}\" conflicts with a mapped field's \"name\" attribute."
    ))
}

/// `MappingException::invalidTargetDocument()`.
pub fn invalid_target_document(
    target_document: &str,
    owning_class: &str,
    owning_field: &str,
) -> Thrown {
    new(format!(
        "Target document class '{target_document}' used in field '{owning_field}' of class '{owning_class}' does not exist."
    ))
}

/// `MappingException::missingFieldName()`.
pub fn missing_field_name(class_name: &str) -> Thrown {
    new(format!(
        "The Document class '{class_name}' field mapping misses the 'fieldName' attribute."
    ))
}

/// `MappingException::classIsNotAValidDocument()`.
pub fn class_is_not_a_valid_document(class_name: &str) -> Thrown {
    new(format!(
        "Class {class_name} is not a valid document or mapped super class."
    ))
}

/// `MappingException::classCanOnlyBeMappedByOneAbstractDocument()`, with
/// the short names of the attribute classes.
pub fn class_can_only_be_mapped_by_one_abstract_document(
    class_name: &str,
    mapped_as: &str,
    offending: &str,
) -> Thrown {
    new(format!(
        "Can not map class '{class_name}' as {offending} because it was already mapped as {mapped_as}."
    ))
}

/// `MappingException::identifierRequired()`.
pub fn identifier_required(document_name: &str) -> Thrown {
    new(format!(
        "No identifier/primary key specified for Document '{document_name}'. Every Document must have an identifier/primary key."
    ))
}

/// `MappingException::missingIdGeneratorClass()`.
pub fn missing_id_generator_class(class_name: &str) -> Thrown {
    new(format!(
        "The class-option for the custom ID generator is missing in class {class_name}."
    ))
}

/// `MappingException::cascadeOnEmbeddedNotAllowed()`.
pub fn cascade_on_embedded_not_allowed(class_name: &str, field_name: &str) -> Thrown {
    new(format!(
        "Cascade on {class_name}::{field_name} is not allowed."
    ))
}

/// `MappingException::simpleReferenceRequiresTargetDocument()`.
pub fn simple_reference_requires_target_document(class_name: &str, field_name: &str) -> Thrown {
    new(format!(
        "Target document must be specified for identifier reference: {class_name}::{field_name}"
    ))
}

/// `MappingException::simpleReferenceMustNotTargetDiscriminatedDocument()`.
pub fn simple_reference_must_not_target_discriminated_document(target_document: &str) -> Thrown {
    new(format!(
        "Identifier reference must not target document using Single Collection Inheritance, {target_document} targeted."
    ))
}

/// `MappingException::owningAndInverseReferencesRequireTargetDocument()`.
pub fn owning_and_inverse_references_require_target_document(
    class_name: &str,
    field_name: &str,
) -> Thrown {
    new(format!(
        "Target document must be specified for owning/inverse sides of reference: {class_name}::{field_name}"
    ))
}

/// `MappingException::invalidStorageStrategy()`.
pub fn invalid_storage_strategy(
    class_name: &str,
    field_name: &str,
    type_name: &str,
    strategy: &str,
) -> Thrown {
    new(format!(
        "Invalid strategy {strategy} used in {class_name}::{field_name} with type {type_name}"
    ))
}

/// `MappingException::mustNotChangeIdentifierFieldsType()`.
pub fn must_not_change_identifier_fields_type(class_name: &str, field_name: &str) -> Thrown {
    new(format!(
        "{class_name}::{field_name} was declared an identifier and must stay this way."
    ))
}

/// `MappingException::nonEnumTypeMapped()`.
pub fn non_enum_type_mapped(class_name: &str, field_name: &str, enum_type: &str) -> Thrown {
    new(format!(
        "Attempting to map a non-enum type {enum_type} as an enum: {class_name}::{field_name}"
    ))
}

/// `MappingException::nonBackedEnumMapped()`.
pub fn non_backed_enum_mapped(class_name: &str, field_name: &str, enum_type: &str) -> Thrown {
    new(format!(
        "Attempting to map a non-backed enum {enum_type}: {class_name}::{field_name}"
    ))
}

/// `MappingException::unsupportedTypeForAutoGenerator()`.
pub fn unsupported_type_for_auto_generator(class_name: &str, type_name: &str) -> Thrown {
    new(format!(
        "The type \"{type_name}\" can not be used for auto ID generation in class \"{class_name}\"."
    ))
}

/// `MappingException::unlistedClassInDiscriminatorMap()`.
pub fn unlisted_class_in_discriminator_map(class_name: &str) -> Thrown {
    new(format!(
        "Document class \"{class_name}\" is unlisted in the discriminator map."
    ))
}

/// `MappingException::invalidClassInReferenceDiscriminatorMap()`.
pub fn invalid_class_in_reference_discriminator_map(
    class_name: &str,
    owning_class: &str,
    field_name: &str,
) -> Thrown {
    new(format!(
        "Document class '{class_name}' used in the discriminator map of field '{field_name}' in class '{owning_class}' does not exist."
    ))
}

/// `MappingException::invalidClassInDiscriminatorMap()`.
pub fn invalid_class_in_discriminator_map(class_name: &str, owning_class: &str) -> Thrown {
    new(format!(
        "Document class '{class_name}' used in the discriminator map of class '{owning_class}' does not exist."
    ))
}

/// `MappingException::invalidDiscriminatorValue()`.
pub fn invalid_discriminator_value(value: &str, owning_class: &str) -> Thrown {
    new(format!(
        "Discriminator value '{value}' used in the declaration of class '{owning_class}' does not exist."
    ))
}

/// `MappingException::collectionClassDoesNotImplementCommonInterface()`.
pub fn collection_class_does_not_implement_common_interface(
    class_name: &str,
    field_name: &str,
    collection_class: &str,
) -> Thrown {
    new(format!(
        "{collection_class} used as custom collection class for {class_name}::{field_name} has to implement Doctrine\\Common\\Collections\\Collection interface."
    ))
}

/// `MappingException::atomicCollectionStrategyNotAllowed()`.
pub fn atomic_collection_strategy_not_allowed(
    strategy: &str,
    class_name: &str,
    field_name: &str,
) -> Thrown {
    new(format!(
        "{strategy} collection strategy can be used only in top level document, used in {class_name}::{field_name}"
    ))
}

/// `MappingException::repositoryMethodCanNotBeCombinedWithSkipLimitAndSort()`.
pub fn repository_method_can_not_be_combined_with_skip_limit_and_sort(
    class_name: &str,
    field_name: &str,
) -> Thrown {
    new(format!(
        "'repositoryMethod' used on '{field_name}' in class '{class_name}' can not be combined with skip, limit or sort."
    ))
}

/// `MappingException::referencePrimersOnlySupportedForInverseReferenceMany()`.
pub fn reference_primers_only_supported_for_inverse_reference_many(
    class_name: &str,
    field_name: &str,
) -> Thrown {
    new(format!(
        "Cannot use reference priming on '{field_name}' in class '{class_name}'. Reference priming is only supported for inverse references"
    ))
}

/// `MappingException::referenceManySortMustNotBeUsedWithNonSetCollectionStrategy()`.
pub fn reference_many_sort_must_not_be_used_with_non_set_collection_strategy(
    class_name: &str,
    field_name: &str,
    strategy: &str,
) -> Thrown {
    new(format!(
        "ReferenceMany's sort can not be used with addToSet and pushAll strategies, {strategy} used in {class_name}::{field_name}"
    ))
}

/// `MappingException::invalidRepositoryClass()`.
pub fn invalid_repository_class(
    class_name: &str,
    repository_class: &str,
    expected_repository_class: &str,
) -> Thrown {
    new(format!(
        "Invalid repository class \"{repository_class}\" for mapped class \"{class_name}\". It must be an instance of \"{expected_repository_class}\"."
    ))
}

/// `mappingNotFoundInClassNorDescendants()`.
pub fn mapping_not_found_in_class_nor_descendants(class_name: &str, field_name: &str) -> Thrown {
    new(format!(
        "No mapping found for field '{field_name}' in class '{class_name}' nor its descendants."
    ))
}

/// `referenceFieldConflict()`.
pub fn reference_field_conflict(field_name: &str, class_name: &str, class_name_2: &str) -> Thrown {
    new(format!(
        "Reference mapping for field '{field_name}' in class '{class_name}' conflicts with one mapped in class '{class_name_2}'."
    ))
}

//! `Doctrine\ODM\MongoDB\PersistentCollection\PersistentCollectionException`.
//!
//! Upstream: doctrine/mongodb-odm src/PersistentCollection/PersistentCollectionException.php

use php2rs_compatibility_tools::value::Thrown;

use crate::mongodb_exception;

/// The PHP class.
pub const CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionException";

fn new(message: impl Into<String>) -> Thrown {
    mongodb_exception::register_classes();
    Thrown::new(CLASS, message.into(), 0)
}

/// `directoryNotWritable()`.
pub fn directory_not_writable() -> Thrown {
    new("Your PersistentCollection directory must be writable.")
}

/// `directoryRequired()`.
pub fn directory_required() -> Thrown {
    new("You must configure a PersistentCollection directory. See docs for details.")
}

/// `namespaceRequired()`.
pub fn namespace_required() -> Thrown {
    new("You must configure a PersistentCollection namespace. See docs for details")
}

/// `invalidParameterTypeHint()`.
pub fn invalid_parameter_type_hint(
    class_name: &str,
    method_name: &str,
    parameter_name: &str,
) -> Thrown {
    new(format!(
        "The type hint of parameter \"{parameter_name}\" in method \"{method_name}\" in class \"{class_name}\" is invalid."
    ))
}

/// `invalidReturnTypeHint()`.
pub fn invalid_return_type_hint(class_name: &str, method_name: &str) -> Thrown {
    new(format!(
        "The return type of method \"{method_name}\" in class \"{class_name}\" is invalid."
    ))
}

/// `parentClassRequired()`.
pub fn parent_class_required(class_name: &str, method_name: &str) -> Thrown {
    new(format!(
        "The method \"{method_name}\" in class \"{class_name}\" defines a parent return type, but the class does not extend any class."
    ))
}

/// `ownerRequiredToLoadCollection()`.
pub fn owner_required_to_load_collection() -> Thrown {
    new("Cannot load persistent collection without an owner.")
}

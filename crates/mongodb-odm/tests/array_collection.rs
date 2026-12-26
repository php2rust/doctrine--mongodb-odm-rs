//! `new ArrayCollection([...])` as the value of a property.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_doctrine_collections::object::ArrayCollectionObject;

/// `new ArrayCollection($elements)`.
pub fn array_collection(elements: impl IntoIterator<Item = Value>) -> Value {
    ArrayCollectionObject::value(PhpArray::list(elements))
}

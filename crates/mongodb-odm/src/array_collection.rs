//! `ArrayCollection` as a class that a document's own collection class can
//! extend (`class Tags extends ArrayCollection`).
//!
//! An `ArrayCollection` itself is an [`ArrayCollectionObject`]; a child
//! class is declared like a document, and gets the methods below from its
//! parent. Its elements are in the property `elements`.
//!
//! Upstream: none

#![expect(clippy::disallowed_types, reason = "a class shares its constructor")]

use std::sync;
use std::sync::Once;

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_collections::ArrayCollection;
use php2rs_doctrine_collections::object::{
    ARRAY_COLLECTION, ArrayCollectionObject, METHODS, MethodCall,
};
use php2rs_doctrine_persistence::php_reflection::{self, ClassInfo, MethodInfo, PropertyInfo};

use crate::object::{self, DocumentObject, register_method};

/// `Doctrine\Common\Collections\Collection`.
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";

const ELEMENTS: &str = "elements";

/// Declares the interface and the class for PHP's reflection.
pub fn register() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        if !php_reflection::interface_exists(COLLECTION) {
            php_reflection::register_class(ClassInfo::interface(COLLECTION));
        }
        if php_reflection::class_exists(ARRAY_COLLECTION) {
            return;
        }
        let mut info = ClassInfo::class(ARRAY_COLLECTION)
            .implements(COLLECTION)
            .property(
                PropertyInfo::new(ELEMENTS)
                    .private()
                    .default_value(Value::Array(PhpArray::new())),
            )
            .new_instance(sync::Arc::new(|| {
                let object: Object = ArrayCollectionObject::new(PhpArray::new());
                Ok(object)
            }));
        for name in METHODS {
            info = info.method(MethodInfo::new(name));
            register_method(
                ARRAY_COLLECTION,
                name,
                object::method(move |this, call| {
                    MethodCall::new(ARRAY_COLLECTION, name, call.arguments)
                        .unwrap_or_else(|| Err(Thrown::new("Error", name, 0)))
                        .and_then(|call| apply(this, call))
                }),
            );
        }
        register_method(
            ARRAY_COLLECTION,
            "__construct",
            object::method(|this, call| {
                if let Some(elements) = call.arguments.first() {
                    php_reflection::write_property(&**this, ELEMENTS, Some(elements.clone()))?;
                }
                Ok(Value::Null)
            }),
        );
        php_reflection::register_class(info);
    });
}

/// Whether the object is of a class that extends `ArrayCollection`.
pub fn is_collection(object: &DocumentObject) -> bool {
    object.get(ELEMENTS).is_some()
        && php_reflection::is_a(PhpObject::class(object), ARRAY_COLLECTION)
}

/// The elements of an object of a class that extends `ArrayCollection`.
pub fn elements(object: &DocumentObject) -> PhpArray {
    match object.get(ELEMENTS) {
        Some(Value::Array(elements)) => elements,
        _ => PhpArray::new(),
    }
}

/// Changes or reads the elements with a method of `ArrayCollection`.
fn apply(this: &Object, call: MethodCall) -> Result<Value, Thrown> {
    let Some(object) = this.downcast_ref::<DocumentObject>() else {
        return Err(Thrown::new("Error", "Not a collection", 0));
    };
    let mut collection = ArrayCollection::new(elements(object));
    let answer = call.apply(&mut collection)?;
    object.set(ELEMENTS, Value::Array(collection.to_array()));
    Ok(answer)
}

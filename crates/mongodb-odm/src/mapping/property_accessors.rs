//! The property accessors through which class metadata reads and writes a
//! document's mapped properties (`Mapping\PropertyAccessors\*`), as
//! implementations of doctrine/persistence's `PropertyAccessor`.
//!
//! `getValue()` reads the raw value (`((array) $object)[$key] ?? null`):
//! an uninitialized typed property reads as `null`, and so does a property
//! of a lazy ghost that is not loaded yet. `setValue()` does not load the
//! ghost either (`setRawValueWithoutLazyInitialization()`).
//!
//! Upstream: doctrine/mongodb-odm src/Mapping/PropertyAccessors/PropertyAccessor.php src/Mapping/PropertyAccessors/PropertyAccessorFactory.php src/Mapping/PropertyAccessors/RawValuePropertyAccessor.php src/Mapping/PropertyAccessors/TypedNoDefaultPropertyAccessor.php src/Mapping/PropertyAccessors/ReadonlyAccessor.php src/Mapping/PropertyAccessors/EnumPropertyAccessor.php

#![expect(
    clippy::disallowed_types,
    reason = "an accessor wraps its parent accessor, which class metadata shares with subclasses"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpObject, Thrown, Value, compare};
use php2rs_doctrine_persistence::php_reflection::{self, PropertyAccessor, ReflectionProperty};
use php2rs_doctrine_persistence::reflection::EnumReflectionProperty;

use crate::mongodb_exception;
use crate::object::DocumentObject;

/// `$property->isInitialized($object)`, which initializes a lazy ghost
/// whose property is still lazy.
fn is_initialized(property: &ReflectionProperty, object: &dyn PhpObject) -> Result<bool, Thrown> {
    if let Some(document) = DocumentObject::of(object) {
        document.initialize_for(property.get_name())?;
    }
    Ok(property.is_initialized(object))
}

/// A shared property accessor.
pub type Accessor = Arc<dyn PropertyAccessor>;

/// `RawValuePropertyAccessor`.
#[derive(Debug, Clone)]
pub struct RawValuePropertyAccessor {
    reflection_property: ReflectionProperty,
}

impl RawValuePropertyAccessor {
    /// `RawValuePropertyAccessor::fromReflectionProperty()`.
    pub const fn new(reflection_property: ReflectionProperty) -> Self {
        Self {
            reflection_property,
        }
    }
}

impl PropertyAccessor for RawValuePropertyAccessor {
    fn reflection(&self) -> &ReflectionProperty {
        &self.reflection_property
    }

    fn get_value(&self, object: &dyn PhpObject) -> Result<Value, Thrown> {
        let name = self.reflection_property.get_name();
        if let Some(document) = DocumentObject::of(object) {
            return Ok(document.get(name).unwrap_or_default());
        }
        Ok(match php_reflection::read_property(object, name) {
            Some(Ok(value)) => value,
            _ => Value::Null,
        })
    }

    fn set_value(&self, object: &dyn PhpObject, value: Value) -> Result<(), Thrown> {
        if DocumentObject::of(object).is_some_and(|document| {
            document.set(self.reflection_property.get_name(), value.clone())
        }) {
            return Ok(());
        }
        self.reflection_property.set_value(object, value)
    }
}

/// `TypedNoDefaultPropertyAccessor`: `null` unsets the property, and an
/// uninitialized property reads as `null`.
#[derive(Debug, Clone)]
pub struct TypedNoDefaultPropertyAccessor {
    parent: Accessor,
    reflection_property: ReflectionProperty,
}

impl TypedNoDefaultPropertyAccessor {
    /// Wraps `parent`.
    pub const fn new(parent: Accessor, reflection_property: ReflectionProperty) -> Self {
        Self {
            parent,
            reflection_property,
        }
    }
}

impl PropertyAccessor for TypedNoDefaultPropertyAccessor {
    fn reflection(&self) -> &ReflectionProperty {
        &self.reflection_property
    }

    fn get_value(&self, object: &dyn PhpObject) -> Result<Value, Thrown> {
        if is_initialized(&self.reflection_property, object)? {
            self.parent.get_value(object)
        } else {
            Ok(Value::Null)
        }
    }

    fn set_value(&self, object: &dyn PhpObject, value: Value) -> Result<(), Thrown> {
        if value.is_null() {
            return self.reflection_property.unset_value(object);
        }
        self.parent.set_value(object, value)
    }
}

/// `ReadonlyAccessor`: a readonly property is written once; writing an
/// identical (or, for objects, equal) value again does nothing.
#[derive(Debug, Clone)]
pub struct ReadonlyAccessor {
    parent: Accessor,
    reflection_property: ReflectionProperty,
}

impl ReadonlyAccessor {
    /// Wraps `parent`; `InvalidArgumentException` when the property is not
    /// readonly.
    pub fn new(parent: Accessor, reflection_property: ReflectionProperty) -> Result<Self, Thrown> {
        if !reflection_property.is_readonly() {
            return Err(mongodb_exception::invalid_argument(format!(
                "{}::${} must be readonly property",
                reflection_property.class(),
                reflection_property.get_name()
            )));
        }
        Ok(Self {
            parent,
            reflection_property,
        })
    }
}

impl PropertyAccessor for ReadonlyAccessor {
    fn reflection(&self) -> &ReflectionProperty {
        &self.reflection_property
    }

    fn get_value(&self, object: &dyn PhpObject) -> Result<Value, Thrown> {
        self.parent.get_value(object)
    }

    fn set_value(&self, object: &dyn PhpObject, value: Value) -> Result<(), Thrown> {
        if !is_initialized(&self.reflection_property, object)? {
            return self.parent.set_value(object, value);
        }
        let current = self.parent.get_value(object)?;
        let equal_objects = matches!((&current, &value), (Value::Object(_), Value::Object(_)))
            && compare::loose_equals(&current, &value);
        if !current.identical(&value) && !equal_objects {
            return Err(mongodb_exception::logic(format!(
                "Attempting to change readonly property {}::${}.",
                self.reflection_property.class(),
                self.reflection_property.get_name()
            )));
        }
        Ok(())
    }
}

/// `PropertyAccessorFactory::createPropertyAccessor($className,
/// $propertyName)`.
pub fn create_property_accessor(class_name: &str, property_name: &str) -> Result<Accessor, Thrown> {
    let reflection_property = ReflectionProperty::new(class_name, property_name)?;
    let mut accessor: Accessor =
        Arc::new(RawValuePropertyAccessor::new(reflection_property.clone()));
    if reflection_property
        .get_type()
        .is_some_and(|t| !t.allows_null())
    {
        accessor = Arc::new(TypedNoDefaultPropertyAccessor::new(
            accessor,
            reflection_property.clone(),
        ));
    }
    if reflection_property.is_readonly() {
        accessor = Arc::new(ReadonlyAccessor::new(accessor, reflection_property)?);
    }
    Ok(accessor)
}

/// The property of `$reflFields`: a `ReflectionProperty`, which for a readonly
/// property refuses another value (`ReflectionReadonlyProperty`).
pub(crate) fn reflection_accessor(property: ReflectionProperty) -> Result<Accessor, Thrown> {
    Ok(if property.is_readonly() {
        Arc::new(ReadonlyAccessor::new(Arc::new(property.clone()), property)?)
    } else {
        Arc::new(property)
    })
}

/// `new EnumPropertyAccessor($accessor, $enumType)`.
///
/// Backing values become enum cases on write, and cases their backing values on read (arrays of
/// them too). It is persistence's `EnumReflectionProperty`, which does the
/// same conversions.
pub fn enum_property_accessor(parent: Accessor, enum_type: &str) -> Accessor {
    Arc::new(EnumReflectionProperty::new(parent, enum_type))
}

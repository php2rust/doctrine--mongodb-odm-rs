//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/PropertyAccessors/ReadOnlyAccessorTest.php

use std::fmt::Debug;
use std::sync::Once;

use php_value::compare::loose_equals;
use php_value::{Object, Value};
use php2rust_doctrine_mongodb_odm::mapping::property_accessors::create_property_accessor;
use php2rust_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};

use crate::support::{declare_class_info, get, new_object, set};

const READ_ONLY_VALUE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyValue";
const READ_ONLY_OTHER_VALUE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyOtherValue";
const READ_ONLY_OBJECT_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyObjectClass";
const READ_ONLY_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PropertyAccessors\\ReadOnlyClass";

fn declare() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        declare_class_info(
            ClassInfo::class(READ_ONLY_VALUE)
                .property(PropertyInfo::typed("value", "string", false).no_default()),
        );
        declare_class_info(ClassInfo::class(READ_ONLY_OTHER_VALUE).extends(READ_ONLY_VALUE));
        declare_class_info(
            ClassInfo::class(READ_ONLY_OBJECT_CLASS).property(
                PropertyInfo::typed("property", READ_ONLY_VALUE, false)
                    .readonly()
                    .no_default(),
            ),
        );
        declare_class_info(
            ClassInfo::class(READ_ONLY_CLASS).property(
                PropertyInfo::typed("property", "int", false)
                    .readonly()
                    .no_default(),
            ),
        );
    });
}

/// `new ReadOnlyValue($value)` (or `ReadOnlyOtherValue`).
fn value(class: &str, value: &str) -> Value {
    let object: Object = new_object(class);
    set(&object, "value", value);
    Value::Object(object)
}

fn is_readonly_accessor(accessor: &dyn Debug) -> bool {
    format!("{accessor:?}").starts_with("ReadonlyAccessor")
}

#[test]
fn testReadOnlyProperty() {
    declare();
    let object = new_object(READ_ONLY_CLASS);
    let accessor = create_property_accessor(READ_ONLY_CLASS, "property").unwrap();
    assert!(is_readonly_accessor(&accessor));
    accessor.set_value(&*object, Value::Int(1)).unwrap();
    assert!(loose_equals(&get(&object, "property"), &Value::Int(1)));
    assert!(loose_equals(
        &Value::Int(1),
        &accessor.get_value(&*object).unwrap()
    ));
}

#[test]
fn testReadOnlyPropertyOnlyOnce() {
    declare();
    let object = new_object(READ_ONLY_CLASS);
    let accessor = create_property_accessor(READ_ONLY_CLASS, "property").unwrap();
    assert!(is_readonly_accessor(&accessor));
    accessor.set_value(&*object, Value::Int(1)).unwrap();
    let error = accessor.set_value(&*object, Value::Int(2)).unwrap_err();
    assert_eq!("LogicException", error.class);
}

#[test]
fn testReadOnlyObjectPropertyAcceptsEqualValue() {
    declare();
    let object = new_object(READ_ONLY_OBJECT_CLASS);
    let accessor = create_property_accessor(READ_ONLY_OBJECT_CLASS, "property").unwrap();
    accessor
        .set_value(&*object, value(READ_ONLY_VALUE, "a"))
        .unwrap();
    accessor
        .set_value(&*object, value(READ_ONLY_VALUE, "a"))
        .unwrap();
    assert!(loose_equals(
        &value(READ_ONLY_VALUE, "a"),
        &get(&object, "property")
    ));
}

#[test]
fn testReadOnlyObjectPropertyRejectsDifferentValue() {
    declare();
    let object = new_object(READ_ONLY_OBJECT_CLASS);
    let accessor = create_property_accessor(READ_ONLY_OBJECT_CLASS, "property").unwrap();
    accessor
        .set_value(&*object, value(READ_ONLY_VALUE, "a"))
        .unwrap();
    let error = accessor
        .set_value(&*object, value(READ_ONLY_VALUE, "b"))
        .unwrap_err();
    assert_eq!("LogicException", error.class);
}

#[test]
fn testReadOnlyObjectPropertyRejectsDifferentType() {
    declare();
    let object = new_object(READ_ONLY_OBJECT_CLASS);
    let accessor = create_property_accessor(READ_ONLY_OBJECT_CLASS, "property").unwrap();
    accessor
        .set_value(&*object, value(READ_ONLY_VALUE, "a"))
        .unwrap();
    let error = accessor
        .set_value(&*object, value(READ_ONLY_OTHER_VALUE, "a"))
        .unwrap_err();
    assert_eq!("LogicException", error.class);
}

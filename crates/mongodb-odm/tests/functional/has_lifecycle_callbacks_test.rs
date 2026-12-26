//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/HasLifecycleCallbacksTest.php

use std::sync::Once;

use php2rs_compatibility_tools::value::{Object, PhpArray, Value};
use php2rs_doctrine_mongodb_odm::event;
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Id, MappedSuperclass, MappingAttribute, register_attributes,
};
use php2rs_doctrine_mongodb_odm::object::{register_method, void_method};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};

use crate::require_server;
use crate::support::{TestCase, declare, declare_class_info, get, new_object, set};

macro_rules! class {
    ($name:literal) => {
        concat!("Doctrine\\ODM\\MongoDB\\Tests\\Functional\\", $name)
    };
}

const SUPER: &str = class!("HasLifecycleCallbacksSuper");
const SUPER_ANNOTATED: &str = class!("HasLifecycleCallbacksSuperAnnotated");
const SUB_EXTENDS_SUPER: &str = class!("HasLifecycleCallbacksSubExtendsSuper");
const SUB_EXTENDS_SUPER_ANNOTATED: &str = class!("HasLifecycleCallbacksSubExtendsSuperAnnotated");
const SUB_ANNOTATED_EXTENDS_SUPER: &str = class!("HasLifecycleCallbacksSubAnnotatedExtendsSuper");
const SUB_ANNOTATED_EXTENDS_SUPER_ANNOTATED: &str =
    class!("HasLifecycleCallbacksSubAnnotatedExtendsSuperAnnotated");
const SUB_OVERRIDE_EXTENDS_SUPER: &str = class!("HasLifecycleCallbacksSubOverrideExtendsSuper");
const SUB_OVERRIDE_EXTENDS_SUPER_ANNOTATED: &str =
    class!("HasLifecycleCallbacksSubOverrideExtendsSuperAnnotated");
const SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER: &str =
    class!("HasLifecycleCallbacksSubOverrideAnnotatedExtendsSuper");
const SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER_ANNOTATED: &str =
    class!("HasLifecycleCallbacksSubOverrideAnnotatedExtendsSuperAnnotated");

/// `prePersist()`: `$this->invoked[] = $name`.
fn pre_persist(class: &str, name: &'static str) {
    register_method(
        class,
        "prePersist",
        void_method(move |this, _| {
            let mut invoked = match get(this, "invoked") {
                Value::Array(invoked) => invoked,
                _ => PhpArray::new(),
            };
            let _ = invoked.push(Value::from(name));
            set(this, "invoked", invoked);
            Ok(())
        }),
    );
}

fn declare_fixtures() {
    for (class, annotated) in [(SUPER, false), (SUPER_ANNOTATED, true)] {
        declare_class_info(
            ClassInfo::class(class)
                .abstract_class()
                .property(PropertyInfo::new("id"))
                .property(
                    PropertyInfo::new("invoked").default_value(Value::Array(PhpArray::new())),
                ),
        );
        let mut attributes = ClassAttributes::new(class).class(MappedSuperclass::default());
        if annotated {
            attributes = attributes.class(MappingAttribute::HasLifecycleCallbacks);
        }
        register_attributes(attributes.property("id", [Id::default().into()]).method(
            "prePersist",
            [MappingAttribute::LifecycleCallback(event::PRE_PERSIST)],
        ));
        pre_persist(class, "super");
    }
    for (class, parent, annotated, overrides) in [
        (SUB_EXTENDS_SUPER, SUPER, false, false),
        (SUB_EXTENDS_SUPER_ANNOTATED, SUPER_ANNOTATED, false, false),
        (SUB_ANNOTATED_EXTENDS_SUPER, SUPER, true, false),
        (
            SUB_ANNOTATED_EXTENDS_SUPER_ANNOTATED,
            SUPER_ANNOTATED,
            true,
            false,
        ),
        (SUB_OVERRIDE_EXTENDS_SUPER, SUPER, false, true),
        (
            SUB_OVERRIDE_EXTENDS_SUPER_ANNOTATED,
            SUPER_ANNOTATED,
            false,
            true,
        ),
        (SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER, SUPER, true, true),
        (
            SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER_ANNOTATED,
            SUPER_ANNOTATED,
            true,
            true,
        ),
    ] {
        let mut attributes = ClassAttributes::new(class).class(Document::default());
        if annotated {
            attributes = attributes.class(MappingAttribute::HasLifecycleCallbacks);
        }
        if overrides {
            attributes = attributes.method(
                "prePersist",
                [MappingAttribute::LifecycleCallback(event::PRE_PERSIST)],
            );
            pre_persist(class, "sub");
        }
        declare(class, Some(parent), &[], attributes);
    }
}

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(declare_fixtures);
    TestCase::new(
        test,
        &[
            SUPER,
            SUPER_ANNOTATED,
            SUB_EXTENDS_SUPER,
            SUB_EXTENDS_SUPER_ANNOTATED,
            SUB_ANNOTATED_EXTENDS_SUPER,
            SUB_ANNOTATED_EXTENDS_SUPER_ANNOTATED,
            SUB_OVERRIDE_EXTENDS_SUPER,
            SUB_OVERRIDE_EXTENDS_SUPER_ANNOTATED,
            SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER,
            SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER_ANNOTATED,
        ],
    )
}

/// Persists and flushes a new `$class`, and gives its `$invoked`.
fn invoked(test: &str, class: &str) -> Vec<Value> {
    let t = setup(test);
    let document: Object = new_object(class);
    t.dm.persist(&document).unwrap();
    t.dm.flush().unwrap();
    match get(&document, "invoked") {
        Value::Array(invoked) => invoked.values().cloned().collect(),
        other => panic!("{other:?} is not an array"),
    }
}

#[test]
fn testHasLifecycleCallbacksSubExtendsSuper() {
    require_server!();
    // Neither class is annotated. No callback is invoked.
    assert_eq!(
        Vec::<Value>::new(),
        invoked(
            "HasLifecycleCallbacksTest::testHasLifecycleCallbacksSubExtendsSuper",
            SUB_EXTENDS_SUPER
        )
    );
}

#[test]
fn testHasLifecycleCallbacksSubExtendsSuperAnnotated() {
    require_server!();
    // The sub-class is not annotated, so the callback in the annotated
    // super-class is invoked.
    let invoked = invoked(
        "HasLifecycleCallbacksTest::testHasLifecycleCallbacksSubExtendsSuperAnnotated",
        SUB_EXTENDS_SUPER_ANNOTATED,
    );
    assert_eq!(vec![Value::from("super")], invoked);
}

#[test]
fn testHasLifecycleCallbacksSubAnnotatedExtendsSuper() {
    require_server!();
    // The sub-class is annotated, but the method is declared in the
    // super-class, which is not annotated. No callback is invoked.
    let invoked = invoked(
        "HasLifecycleCallbacksTest::testHasLifecycleCallbacksSubAnnotatedExtendsSuper",
        SUB_ANNOTATED_EXTENDS_SUPER,
    );
    assert_eq!(Vec::<Value>::new(), invoked);
}

#[test]
fn testHasLifecycleCallbacksSubAnnotatedExtendsSuperAnnotated() {
    require_server!();
    // The sub-class is annotated, but it doesn't override the method, so
    // the callback in the annotated super-class is invoked.
    let invoked = invoked(
        "HasLifecycleCallbacksTest::testHasLifecycleCallbacksSubAnnotatedExtendsSuperAnnotated",
        SUB_ANNOTATED_EXTENDS_SUPER_ANNOTATED,
    );
    assert_eq!(vec![Value::from("super")], invoked);
}

#[test]
fn testHasLifecycleCallbacksSubOverrideExtendsSuper() {
    require_server!();
    // Neither class is annotated. No callback is invoked.
    let invoked = invoked(
        "HasLifecycleCallbacksTest::testHasLifecycleCallbacksSubOverrideExtendsSuper",
        SUB_OVERRIDE_EXTENDS_SUPER,
    );
    assert_eq!(Vec::<Value>::new(), invoked);
}

#[test]
fn testHasLifecycleCallbacksSubOverrideExtendsSuperAnnotated() {
    require_server!();
    // The sub-class is invoked because it overrides the method in the
    // annotated super-class.
    let invoked = invoked(
        "HasLifecycleCallbacksTest::testHasLifecycleCallbacksSubOverrideExtendsSuperAnnotated",
        SUB_OVERRIDE_EXTENDS_SUPER_ANNOTATED,
    );
    assert_eq!(vec![Value::from("sub")], invoked);
}

#[test]
fn testHasLifecycleCallbacksSubOverrideAnnotatedExtendsSuper() {
    require_server!();
    // The sub-class is invoked because it overrides the method and is
    // annotated.
    let invoked = invoked(
        "HasLifecycleCallbacksTest::testHasLifecycleCallbacksSubOverrideAnnotatedExtendsSuper",
        SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER,
    );
    assert_eq!(vec![Value::from("sub")], invoked);
}

#[test]
fn testHasLifecycleCallbacksSubOverrideAnnotatedExtendsSuperAnnotated() {
    require_server!();
    // Since both classes are annotated and declare the method, the callback
    // is registered once and the sub-class is invoked.
    let invoked = invoked(
        "HasLifecycleCallbacksTest::testHasLifecycleCallbacksSubOverrideAnnotatedExtendsSuperAnnotated",
        SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER_ANNOTATED,
    );
    assert_eq!(vec![Value::from("sub")], invoked);
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/LifecycleTest.php
//!
//! `prePersistPreUpdate()` sets the children to a PHP array where upstream
//! makes an `ArrayCollection`: the ODM reads both the same way.

use std::sync::Once;

use php_value::{Object, PhpArray, Value};
use php2rust_doctrine_mongodb_odm::event;
use php2rust_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, EmbedOne, EmbeddedDocument, Field, Id, MappingAttribute,
    ReferenceMany,
};
use php2rust_doctrine_mongodb_odm::object::{register_method, void_method};

use crate::require_server;
use crate::support::{TestCase, count, declare, get, new_object, set};

const PARENT_OBJECT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ParentObject";
const CHILD_OBJECT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildObject";
const CHILD_EMBEDDED_OBJECT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildEmbeddedObject";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut children = ReferenceMany::target(CHILD_OBJECT);
        children.reference.cascade = Value::from("all");
        declare(
            PARENT_OBJECT,
            None,
            &["id", "children", "name", "childEmbedded", "child"],
            ClassAttributes::new(PARENT_OBJECT)
                .class(Document::default())
                .class(MappingAttribute::HasLifecycleCallbacks)
                .property("id", [Id::default().into()])
                .property("children", [children.into()])
                .property("name", [Field::typed("string").into()])
                .property(
                    "childEmbedded",
                    [EmbedOne::target(CHILD_EMBEDDED_OBJECT).into()],
                )
                .method(
                    "prePersistPreUpdate",
                    [
                        MappingAttribute::LifecycleCallback(event::PRE_PERSIST),
                        MappingAttribute::LifecycleCallback(event::PRE_UPDATE),
                    ],
                )
                .method(
                    "preUpdate",
                    [MappingAttribute::LifecycleCallback(event::PRE_UPDATE)],
                ),
        );
        register_method(
            PARENT_OBJECT,
            "prePersistPreUpdate",
            void_method(|this, _| {
                set(this, "children", PhpArray::list([get(this, "child")]));
                Ok(())
            }),
        );
        register_method(
            PARENT_OBJECT,
            "preUpdate",
            void_method(|this, _| {
                let Value::Object(embedded) = get(this, "childEmbedded") else {
                    panic!("an embedded child");
                };
                set(&embedded, "name", "changed");
                Ok(())
            }),
        );
        declare(
            CHILD_OBJECT,
            None,
            &["id", "name"],
            ClassAttributes::new(CHILD_OBJECT)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("name", [Field::typed("string").into()]),
        );
        declare(
            CHILD_EMBEDDED_OBJECT,
            None,
            &["name"],
            ClassAttributes::new(CHILD_EMBEDDED_OBJECT)
                .class(EmbeddedDocument)
                .property("name", [Field::typed("string").into()]),
        );
    });
    TestCase::new(test, &[PARENT_OBJECT, CHILD_OBJECT, CHILD_EMBEDDED_OBJECT])
}

/// `new ParentObject('parent', new ChildObject('child'), new
/// ChildEmbeddedObject('child embedded'))`.
fn new_parent() -> Object {
    let child = new_object(CHILD_OBJECT);
    set(&child, "name", "child");
    let child_embedded = new_object(CHILD_EMBEDDED_OBJECT);
    set(&child_embedded, "name", "child embedded");
    let parent = new_object(PARENT_OBJECT);
    set(&parent, "name", "parent");
    set(&parent, "child", Value::Object(child));
    set(&parent, "childEmbedded", Value::Object(child_embedded));
    parent
}

#[test]
fn testEventOnDoubleFlush() {
    require_server!();
    let t = setup("LifecycleTest::testEventOnDoubleFlush");
    let parent = new_parent();
    t.dm.persist(&parent).unwrap();
    t.dm.flush().unwrap();

    assert_eq!(1, count(&get(&parent, "children")));

    set(&parent, "name", "parent #changed");

    t.dm.flush().unwrap();
    t.dm.flush().unwrap();

    assert_eq!(1, count(&get(&parent, "children")));

    t.dm.clear().unwrap();

    let parent =
        t.dm.get_repository(PARENT_OBJECT)
            .unwrap()
            .find(&get(&parent, "id"))
            .unwrap()
            .expect("the parent");
    assert_eq!(Value::from("parent #changed"), get(&parent, "name"));
    assert_eq!(1, count(&get(&parent, "children")));
    let Value::Object(embedded) = get(&parent, "childEmbedded") else {
        panic!("an embedded child");
    };
    assert_eq!(Value::from("changed"), get(&embedded, "name"));
}

#[test]
fn testEventEmptyFlush() {
    require_server!();
    let t = setup("LifecycleTest::testEventEmptyFlush");
    let parent = new_parent();
    t.dm.persist(&parent).unwrap();
    t.dm.flush().unwrap();

    set(&parent, "name", "parent #changed");

    t.dm.flush().unwrap();
    t.dm.clear().unwrap();

    let parent =
        t.dm.get_repository(PARENT_OBJECT)
            .unwrap()
            .find(&get(&parent, "id"))
            .unwrap()
            .expect("the parent");
    assert_eq!(1, count(&get(&parent, "children")));
}

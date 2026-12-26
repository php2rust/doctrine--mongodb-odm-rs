//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReadOnlyObjectIdentifierReferenceTest.php
//!
//! The other rows need the `uuid` type, which is not ported.

use std::sync::Once;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, ReferenceOne, register_attributes,
};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo};

use crate::require_server;
use crate::support::{
    TestCase, declare_class_info, flush_and_clear, get, is_uninitialized, new_object, object, set,
};

const TARGET: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyStringIdTarget";
const REFERRER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReadonlyStringIdReferrer";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let typed = |name: &str, ty: &str| PropertyInfo::typed(name, ty, false).no_default();
        declare_class_info(
            ClassInfo::class(TARGET)
                .property(typed("id", "string").readonly())
                .property(typed("name", "string")),
        );
        let mut id = Id::strategy("none");
        id.field.r#type = Some("string".to_owned());
        register_attributes(
            ClassAttributes::new(TARGET)
                .class(Document::default())
                .property("id", [id.into()])
                .property("name", [Field::default().into()]),
        );
        declare_class_info(
            ClassInfo::class(REFERRER)
                .property(typed("id", "string"))
                .property(typed("target", TARGET)),
        );
        let mut target = ReferenceOne::target(TARGET);
        "id".clone_into(&mut target.0.store_as);
        register_attributes(
            ClassAttributes::new(REFERRER)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("target", [target.into()]),
        );
    });
    TestCase::new(test, &[TARGET, REFERRER])
}

#[test]
fn testReadonlyScalarIdentifierReference() {
    require_server!();
    let t = setup("ReadOnlyObjectIdentifier::testReadonlyScalarIdentifierReference");
    let target = new_object(TARGET);
    set(&target, "id", "foo");
    set(&target, "name", "Target");
    t.dm.persist(&target).unwrap();
    let referrer = new_object(REFERRER);
    set(&referrer, "target", Value::Object(target));
    t.dm.persist(&referrer).unwrap();
    flush_and_clear(&t);

    let repository = t.dm.get_repository(REFERRER).unwrap();
    let referrer = repository
        .find_one_by(&PhpArray::new(), None)
        .unwrap()
        .expect("the referrer");

    let target = get(&referrer, "target");
    let target = object(&target);
    assert!(is_uninitialized(&t, target));
    assert_eq!(Value::from("foo"), get(target, "id"));
    assert_eq!(Value::from("Target"), get(target, "name"));
}

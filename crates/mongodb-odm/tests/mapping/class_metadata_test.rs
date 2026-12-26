//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/ClassMetadataTest.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value};
use php2rs_doctrine_mongodb_odm::event;

use crate::documents::{ALBUM, SONG, SPECIAL_USER, USER, new_album, new_user, test_case};
use crate::require_server;
use crate::support::{
    TestCase, flush_and_clear, get, is_lazy_object, is_uninitialized, new_object, object, thrown,
};

/// A saved album, and a reference to it after `clear()`.
fn album_reference(test: &str) -> (TestCase, Object, Object) {
    let t = test_case(test, &[ALBUM, SONG]);
    let document = new_album("ten");
    t.dm.persist(&document).unwrap();
    flush_and_clear(&t);
    let proxy = t.dm.get_reference(ALBUM, &get(&document, "id")).unwrap();
    (t, document, proxy)
}

#[test]
fn testGetFieldValueInitializesProxy() {
    require_server!();
    let (t, document, proxy) =
        album_reference("ClassMetadataTest::testGetFieldValueInitializesProxy");
    let metadata = t.dm.get_class_metadata(ALBUM).unwrap();

    assert_eq!(
        get(&document, "name"),
        metadata.get_field_value(&proxy, "name").unwrap()
    );
    assert!(is_lazy_object(&proxy));
    assert!(!is_uninitialized(&t, &proxy));
}

#[test]
fn testGetFieldValueOfIdentifierDoesNotInitializeProxy() {
    require_server!();
    let (t, document, proxy) =
        album_reference("ClassMetadataTest::testGetFieldValueOfIdentifierDoesNot");
    let metadata = t.dm.get_class_metadata(ALBUM).unwrap();

    assert_eq!(
        get(&document, "id"),
        metadata.get_field_value(&proxy, "id").unwrap()
    );
    assert!(is_lazy_object(&proxy));
    assert!(is_uninitialized(&t, &proxy));
}

#[test]
fn testSetFieldValueWithProxy() {
    require_server!();
    let (t, document, proxy) = album_reference("ClassMetadataTest::testSetFieldValueWithProxy");
    assert!(is_lazy_object(&proxy));

    let metadata = t.dm.get_class_metadata(ALBUM).unwrap();
    metadata
        .set_field_value(&proxy, "name", Value::from("nevermind"))
        .unwrap();

    flush_and_clear(&t);

    let proxy = t.dm.get_reference(ALBUM, &get(&document, "id")).unwrap();
    assert!(is_lazy_object(&proxy));
    assert_eq!(ALBUM, proxy.class());

    assert_eq!(Value::from("nevermind"), get(&proxy, "name"));
}

#[test]
fn testInvokeLifecycleCallbacksShouldRequireInstanceOfClass() {
    let t = test_case(
        "ClassMetadataTest::testInvokeLifecycleCallbacksShouldRequire",
        &[],
    );
    let class = t.dm.get_class_metadata(USER).unwrap();
    let document = StdClass::object(PhpArray::new());
    let document = object(&document);
    assert_eq!("stdClass", document.class());

    let (exception, message) =
        thrown(class.invoke_lifecycle_callbacks(event::PRE_PERSIST, document, None));
    assert_eq!("InvalidArgumentException", exception);
    assert_eq!(
        "Expected document class \"Documents\\User\"; found: \"stdClass\"",
        message
    );
}

#[test]
fn testInvokeLifecycleCallbacksAllowsInstanceOfClass() {
    let t = test_case(
        "ClassMetadataTest::testInvokeLifecycleCallbacksAllows",
        &[SPECIAL_USER],
    );
    let class = t.dm.get_class_metadata(USER).unwrap();
    let document = new_object(SPECIAL_USER);
    assert!(document.instance_of(SPECIAL_USER));

    class
        .invoke_lifecycle_callbacks(event::PRE_PERSIST, &document, None)
        .unwrap();
}

#[test]
fn testInvokeLifecycleCallbacksShouldAllowProxyOfExactClass() {
    require_server!();
    let t = test_case(
        "ClassMetadataTest::testInvokeLifecycleCallbacksShouldAllowProxy",
        &[],
    );
    let document = new_user();
    t.dm.persist(&document).unwrap();
    flush_and_clear(&t);

    let class = t.dm.get_class_metadata(USER).unwrap();
    let proxy = t.dm.get_reference(USER, &get(&document, "id")).unwrap();

    assert!(proxy.instance_of(USER));

    class
        .invoke_lifecycle_callbacks(event::PRE_PERSIST, &proxy, None)
        .unwrap();
}

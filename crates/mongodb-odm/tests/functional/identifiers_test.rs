//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/IdentifiersTest.php

use php2rs_compatibility_tools::value::Value;

use crate::documents::{EVENT, USER, new_user, test_case};
use crate::require_server;
use crate::support::{
    flush_and_clear, get, is_lazy_object, is_uninitialized, new_object, object, set,
};

#[test]
fn testGetIdentifierValue() {
    require_server!();
    let t = test_case("IdentifiersTest::testGetIdentifierValue", &[EVENT]);
    let user = new_user();
    set(&user, "username", "jwage");
    let event = new_object(EVENT);
    set(&event, "title", "test event title");
    set(&event, "user", Value::Object(user.clone()));
    t.dm.persist(&user).unwrap();
    t.dm.persist(&event).unwrap();
    flush_and_clear(&t);

    let find = || {
        let repository = t.dm.get_repository(EVENT).unwrap();
        repository
            .find(&get(&event, "id"))
            .unwrap()
            .expect("the event")
    };
    let test = find();
    let user_test = get(&test, "user");
    let user_test = object(&user_test);
    assert_eq!(get(&user, "id"), get(user_test, "id"));
    assert!(is_lazy_object(user_test));
    assert!(is_uninitialized(&t, user_test));

    t.dm.clear().unwrap();

    let class = t.dm.get_class_metadata(user_test.class()).unwrap();
    assert_eq!(USER, user_test.class());

    let test = find();
    let found_user = get(&test, "user");
    let found_user = object(&found_user);
    assert_eq!(get(&user, "id"), class.get_identifier_value(&user).unwrap());
    assert_eq!(
        get(&user, "id"),
        class.get_field_value(found_user, "id").unwrap()
    );
    assert!(is_lazy_object(found_user));
    assert!(is_uninitialized(&t, found_user));

    assert_eq!(Value::from("jwage"), get(found_user, "username"));
    assert!(!is_uninitialized(&t, found_user));
}

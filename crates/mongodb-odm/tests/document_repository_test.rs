//! Upstream: doctrine/mongodb-odm tests/Tests/DocumentRepositoryTest.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};

use crate::documents::{USER, new_user, test_case};
use crate::require_server;
use crate::support::{TestCase, get, set};

fn persist_all(t: &TestCase, documents: &[&Object]) {
    for document in documents {
        t.dm.persist(document).unwrap();
    }
    t.dm.flush().unwrap();
}

/// Foundry's repositories call `findAll()` and `findBy()` with every
/// argument, and count the result.
#[test]
fn finders_sort_limit_and_skip() {
    require_server!();
    let t = test_case("finders_sort_limit_and_skip", &[]);
    let users: Vec<Object> = ["d", "a", "c", "b"]
        .into_iter()
        .map(|name| {
            let user = new_user();
            set(&user, "username", name);
            set(&user, "hits", i64::from(name < "c"));
            user
        })
        .collect();
    persist_all(&t, &users.iter().collect::<Vec<_>>());
    t.dm.clear().unwrap();

    let repository = t.dm.get_repository(USER).unwrap();
    let names = |users: Vec<Object>| -> Vec<Value> {
        users.iter().map(|user| get(user, "username")).collect()
    };
    assert_eq!(4, repository.find_all().unwrap().len());
    let sort = php_array! { "username" => "asc" };
    assert_eq!(
        vec![Value::from("b"), Value::from("c")],
        names(
            repository
                .find_by(&PhpArray::new(), Some(&sort), Some(2), Some(1))
                .unwrap()
        )
    );
    assert_eq!(
        vec![Value::from("a"), Value::from("b")],
        names(
            repository
                .find_by(&php_array! { "hits" => 1_i64 }, Some(&sort), None, None)
                .unwrap()
        )
    );
    assert!(
        repository
            .find_by(&php_array! { "username" => "z" }, None, None, None)
            .unwrap()
            .is_empty()
    );
    assert!(
        repository
            .find_one_by(&php_array! { "username" => "z" }, None)
            .unwrap()
            .is_none()
    );
}

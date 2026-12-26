//! Upstream: doctrine/mongodb-odm tests/Tests/DocumentRepositoryTest.php

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::ObjectId;

use crate::documents::{
    ACCOUNT, ADDRESS, DEVELOPER, GROUP, PHONENUMBER, SUB_PROJECT, USER, new_developer, new_group,
    new_phonenumber, new_project, new_user, set_account, test_case,
};
use crate::require_server;
use crate::support::{TestCase, append, assert_same, get, new_object, object, set};

/// `new ObjectId($document->getId())`.
fn object_id(document: &Object) -> Value {
    let id = get(document, "id").to_php_string().expect("a string id");
    ObjectId::parse(id.as_bytes())
        .expect("an ObjectId")
        .object()
}

fn collection_name(t: &TestCase, class: &str) -> String {
    t.dm.get_document_collection(class)
        .unwrap()
        .collection_name()
        .to_owned()
}

/// `assertEquals($expectedQuery, $persister->prepareQueryOrNewObj([$field =>
/// $value]))`.
fn assert_query(t: &TestCase, class: &str, field: &str, value: &Object, expected: PhpArray) {
    let mut criteria = PhpArray::new();
    criteria.insert(field, Value::Object(value.clone()));
    let query =
        t.dm.get_unit_of_work()
            .get_document_persister(class)
            .unwrap()
            .prepare_query_or_new_obj(&criteria, false)
            .unwrap();
    let (expected, query) = (Value::Array(expected), Value::Array(query));
    assert!(loose_equals(&expected, &query), "{expected:?} != {query:?}");
}

/// `assertSame($expected, $repository->findOneBy([$field => $value]))`.
fn assert_found_by(t: &TestCase, class: &str, field: &str, value: &Object, expected: &Object) {
    let mut criteria = PhpArray::new();
    criteria.insert(field, Value::Object(value.clone()));
    let found =
        t.dm.get_repository(class)
            .unwrap()
            .find_one_by(&criteria, None)
            .unwrap()
            .expect("a document");
    assert_same(expected, &found);
}

fn persist_all(t: &TestCase, documents: &[&Object]) {
    for document in documents {
        t.dm.persist(document).unwrap();
    }
    t.dm.flush().unwrap();
}

#[test]
fn testFindByRefOneFull() {
    require_server!();
    let t = test_case("DocumentRepositoryTest::testFindByRefOneFull", &[]);
    let user = new_user();
    let account = new_object(ACCOUNT);
    set_account(&user, &account);
    persist_all(&t, &[&user, &account]);

    assert_query(
        &t,
        USER,
        "account",
        &account,
        php_array! {
            "account.$ref" => collection_name(&t, ACCOUNT),
            "account.$id" => object_id(&account),
        },
    );
    assert_found_by(&t, USER, "account", &account, &user);
}

#[test]
fn testFindByRefOneWithoutTargetDocumentFull() {
    require_server!();
    let t = test_case(
        "DocumentRepositoryTest::testFindByRefOneWithoutTargetDocumentFull",
        &[],
    );
    let user = new_user();
    let account = new_object(ACCOUNT);
    set_account(&user, &account);
    persist_all(&t, &[&user, &account]);

    let database = t.dm.get_document_database(USER).unwrap();
    assert_query(
        &t,
        ACCOUNT,
        "user",
        &user,
        php_array! {
            "user.$ref" => "users",
            "user.$id" => object_id(&user),
            "user.$db" => database.database_name(),
            "user._doctrine_class_name" => USER,
        },
    );
    assert_found_by(&t, ACCOUNT, "user", &user, &account);
}

#[test]
fn testFindByRefOneWithoutTargetDocumentStoredAsDbRef() {
    require_server!();
    let t = test_case(
        "DocumentRepositoryTest::testFindByRefOneWithoutTargetDocumentStoredAsDbRef",
        &[],
    );
    let user = new_user();
    let account = new_object(ACCOUNT);
    set(&account, "userDbRef", Value::Object(user.clone()));
    persist_all(&t, &[&user, &account]);

    assert_query(
        &t,
        ACCOUNT,
        "userDbRef",
        &user,
        php_array! {
            "userDbRef.$ref" => "users",
            "userDbRef.$id" => object_id(&user),
            "userDbRef._doctrine_class_name" => USER,
        },
    );
    assert_found_by(&t, ACCOUNT, "userDbRef", &user, &account);
}

#[test]
fn testFindDiscriminatedByRefManyFull() {
    require_server!();
    let t = test_case(
        "DocumentRepositoryTest::testFindDiscriminatedByRefManyFull",
        &[],
    );
    let project = new_project(SUB_PROJECT, "mongodb-odm");
    let developer = new_developer("alcaeus", [Value::Object(project.clone())]);
    persist_all(&t, &[&project, &developer]);

    assert_query(
        &t,
        DEVELOPER,
        "projects",
        &project,
        php_array! {
            "projects" => php_array! {
                "$elemMatch" => php_array! {
                    "$ref" => collection_name(&t, SUB_PROJECT),
                    "$id" => object_id(&project),
                    "type" => "sub-project",
                },
            },
        },
    );
    assert_found_by(&t, DEVELOPER, "projects", &project, &developer);
}

#[test]
fn testFindByRefOneSimple() {
    require_server!();
    let t = test_case("DocumentRepositoryTest::testFindByRefOneSimple", &[]);
    let user = new_user();
    let account = new_object(ACCOUNT);
    set(&user, "accountSimple", Value::Object(account.clone()));
    set(&account, "user", Value::Object(user.clone()));
    persist_all(&t, &[&user, &account]);

    assert_found_by(&t, USER, "accountSimple", &account, &user);
}

#[test]
fn testFindByEmbedOne() {
    require_server!();
    let t = test_case("DocumentRepositoryTest::testFindByEmbedOne", &[]);
    let user = new_user();
    let address = new_object(ADDRESS);
    set(&address, "city", "Cracow");
    set(&user, "address", Value::Object(address.clone()));
    persist_all(&t, &[&user]);

    assert_found_by(&t, USER, "address", &address, &user);
}

#[test]
fn testFindByRefManyFull() {
    require_server!();
    let t = test_case("DocumentRepositoryTest::testFindByRefManyFull", &[]);
    let user = new_user();
    let group = new_group("group");
    append(&user, "groups", group.clone());
    let group = object(&group);
    persist_all(&t, &[&user, group]);

    assert_query(
        &t,
        USER,
        "groups",
        group,
        php_array! {
            "groups" => php_array! {
                "$elemMatch" => php_array! {
                    "$ref" => collection_name(&t, GROUP),
                    "$id" => object_id(group),
                },
            },
        },
    );
    assert_found_by(&t, USER, "groups", group, &user);
}

#[test]
fn testFindByRefManySimple() {
    require_server!();
    let t = test_case("DocumentRepositoryTest::testFindByRefManySimple", &[]);
    let user = new_user();
    let group = new_group("group");
    append(&user, "groupsSimple", group.clone());
    let group = object(&group);
    persist_all(&t, &[&user, group]);

    assert_found_by(&t, USER, "groupsSimple", group, &user);
}

#[test]
fn testFindByEmbedMany() {
    require_server!();
    let t = test_case("DocumentRepositoryTest::testFindByEmbedMany", &[]);
    let user = new_user();
    let phonenumber = new_phonenumber("12345678");
    append(&user, "phonenumbers", phonenumber.clone());
    persist_all(&t, &[&user]);

    assert_eq!(PHONENUMBER, object(&phonenumber).class());
    assert_found_by(&t, USER, "phonenumbers", object(&phonenumber), &user);
}

#[test]
fn testFindOneByWithSort() {
    require_server!();
    let t = test_case("DocumentRepositoryTest::testFindOneByWithSort", &[]);
    let george = new_user();
    set(&george, "username", "George");
    let andy = new_user();
    set(&andy, "username", "Andy");
    persist_all(&t, &[&george, &andy]);

    let first = |direction: &str| {
        t.dm.get_repository(USER)
            .unwrap()
            .find_one_by(
                &PhpArray::new(),
                Some(&php_array! { "username" => direction }),
            )
            .unwrap()
            .expect("a user")
    };
    assert_same(&andy, &first("ASC"));
    assert_same(&george, &first("DESC"));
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

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/InheritanceTest.php

use php2rs_compatibility_tools::value::Value;

use crate::documents::{
    DEVELOPER, OTHER_SUB_PROJECT, PROJECT, SUB_PROJECT, new_developer, new_project, test_case,
};
use crate::require_server;
use crate::support::{count, flush_and_clear, get, index, object};

#[test]
fn testInheritanceProxy() {
    require_server!();
    let t = test_case("InheritanceTest::testInheritanceProxy", &[]);
    let projects = [
        new_project(PROJECT, "Main Project"),
        new_project(SUB_PROJECT, "Sub Project"),
        new_project(OTHER_SUB_PROJECT, "Another Sub Project"),
    ];
    let developer = new_developer("avalanche123", projects.map(Value::Object));
    t.dm.persist(&developer).unwrap();
    flush_and_clear(&t);

    let developer =
        t.dm.find(DEVELOPER, &get(&developer, "id"))
            .unwrap()
            .expect("the developer");
    let projects = get(&developer, "projects");

    assert_eq!(3, count(&projects));

    assert!(object(&index(&projects, 0)).instance_of(PROJECT));
    assert!(object(&index(&projects, 1)).instance_of(SUB_PROJECT));
    assert!(object(&index(&projects, 2)).instance_of(OTHER_SUB_PROJECT));
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/Console/Command/Schema/CreateCommandTest.php tests/Tests/Tools/Console/Command/AbstractCommandTestCase.php

use php2rust_doctrine_mongodb_odm::tools::console::command::schema::CreateCommand;
use symfony_console::tester::command_tester::CommandTester;

use super::{execute, lines};
use crate::documents::{USER, test_case};
use crate::require_server;

fn lines_of(test: &str, options: &[(&str, &str)]) -> Vec<String> {
    let case = test_case(test, &[]);
    let mut tester: CommandTester = super::tester(&case, CreateCommand::command().unwrap());
    execute(&mut tester, options);
    lines(&mut tester, "Created ")
}

#[test]
fn testClassScopedCreateOrder() {
    require_server!();
    assert_eq!(
        lines_of(
            "create_command_test_testClassScopedCreateOrder",
            &[("--class", USER), ("--skip-search-indexes", "")]
        ),
        [
            "Created collection for Documents\\User",
            "Created index(es) for Documents\\User"
        ]
    );
}

#[test]
fn testCollectionOnly() {
    require_server!();
    assert_eq!(
        lines_of(
            "create_command_test_testCollectionOnly",
            &[("--class", USER), ("--collection", "")]
        ),
        ["Created collection for Documents\\User"]
    );
}

#[test]
fn testIndexOnly() {
    require_server!();
    assert_eq!(
        lines_of(
            "create_command_test_testIndexOnly",
            &[("--class", USER), ("--index", "")]
        ),
        ["Created index(es) for Documents\\User"]
    );
}

/// Not the indexes: a shared fixture has one the server refuses (its key's
/// order is the string `'1'`), upstream too.
#[test]
fn all_classes_are_created_in_order() {
    require_server!();
    assert_eq!(
        lines_of(
            "all_classes_are_created_in_order",
            &[("--collection", ""), ("--search-index", "")]
        ),
        [
            "Created collections for all classes",
            "Created search indexes for all classes"
        ]
    );
}

/// What fails is written as an error, and the next options are processed.
#[test]
fn a_failed_option_is_written_and_the_others_follow() {
    require_server!();
    let case = test_case("a_failed_option", &[]);
    let mut tester = super::tester(&case, CreateCommand::command().unwrap());
    execute(&mut tester, &[("--class", "Documents\\Address")]);
    assert_eq!(tester.get_status_code().unwrap(), 255);
    assert_eq!(
        tester.get_display(false).unwrap().lines().next().unwrap(),
        "Cannot create document collection for mapped super classes, embedded documents or query result documents."
    );
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/Console/Command/Schema/DropCommandTest.php tests/Tests/Tools/Console/Command/AbstractCommandTestCase.php

use php2rust_doctrine_mongodb_odm::tools::console::command::schema::DropCommand;
use symfony_console::tester::command_tester::CommandTester;

use super::{execute, lines};
use crate::documents::{USER, test_case};
use crate::require_server;

fn lines_of(test: &str, options: &[(&str, &str)]) -> Vec<String> {
    let case = test_case(test, &[]);
    // Pre-create the User collection so index-drop operations do not error
    // with "ns not found".
    case.dm
        .get_schema_manager()
        .create_document_collection(USER, None, None)
        .unwrap();
    let mut tester: CommandTester = super::tester(&case, DropCommand::command().unwrap());
    execute(&mut tester, options);
    lines(&mut tester, "Dropped ")
}

#[test]
fn testClassScopedDropExcludesDatabase() {
    require_server!();
    assert_eq!(
        lines_of(
            "drop_command_test_testClassScopedDropExcludesDatabase",
            &[("--class", USER), ("--skip-search-indexes", "")]
        ),
        [
            "Dropped index(es) for Documents\\User",
            "Dropped collection for Documents\\User"
        ]
    );
}

#[test]
fn testClassScopedDropWithExplicitDbFlagDropsDatabase() {
    require_server!();
    assert_eq!(
        lines_of(
            "drop_command_test_testClassScopedDropWithExplicitDbFlagDropsDatabase",
            &[("--class", USER), ("--db", "")]
        ),
        ["Dropped database for Documents\\User"]
    );
}

#[test]
fn testCollectionOnly() {
    require_server!();
    assert_eq!(
        lines_of(
            "drop_command_test_testCollectionOnly",
            &[("--class", USER), ("--collection", "")]
        ),
        ["Dropped collection for Documents\\User"]
    );
}

#[test]
fn testIndexOnly() {
    require_server!();
    assert_eq!(
        lines_of(
            "drop_command_test_testIndexOnly",
            &[("--class", USER), ("--index", "")]
        ),
        ["Dropped index(es) for Documents\\User"]
    );
}

#[test]
fn testClassScopedDropCombinedFlagsPreservesOrder() {
    require_server!();
    assert_eq!(
        lines_of(
            "drop_command_test_testClassScopedDropCombinedFlagsPreservesOrder",
            &[("--class", USER), ("--collection", ""), ("--index", "")]
        ),
        [
            "Dropped index(es) for Documents\\User",
            "Dropped collection for Documents\\User"
        ]
    );
}

#[test]
fn testAllClassesDropRunsFullOrderIncludingDatabase() {
    require_server!();
    assert_eq!(
        lines_of(
            "drop_command_test_testAllClassesDropRunsFullOrderIncludingDatabase",
            &[("--collection", ""), ("--db", "")]
        ),
        [
            "Dropped collections for all classes",
            "Dropped databases for all classes"
        ]
    );
}

#[test]
fn a_server_without_search_indexes_has_none_to_drop() {
    require_server!();
    assert_eq!(
        lines_of(
            "drop_command_test_a_server_without_search_indexes_has_none_to_drop",
            &[("--class", USER), ("--search-index", "")]
        ),
        ["Dropped search index(es) for Documents\\User"]
    );
}

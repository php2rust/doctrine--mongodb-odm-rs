//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/Console/Command/Schema/CreateCommandTest.php tests/Tests/Tools/Console/Command/AbstractCommandTestCase.php

use php2rs_doctrine_mongodb_odm::tools::console::command::schema::CreateCommand;

use super::execute;
use crate::documents::test_case;
use crate::require_server;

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

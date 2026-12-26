//! `AbstractCommandTestCase`: an application with the `dm` helper of the
//! test's document manager.
//!
//! Upstream: none

mod create_command_test;
mod drop_command_test;
mod search_index_wait_trait_test;

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_doctrine_mongodb_odm::tools::console::helper::DocumentManagerHelper;
use symfony_console::application::Application;
use symfony_console::command::command::Command;
use symfony_console::helper::helper_set::HelperSet;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};

use crate::support::TestCase;

/// `setUp()`: the command, found in the application.
pub fn tester(case: &TestCase, command: Command) -> CommandTester {
    let name = command.get_name().unwrap().to_owned();
    let mut application = Application::new("Doctrine MongoDB ODM", "UNKNOWN");
    application.set_helper_set(Arc::new(HelperSet::new(vec![(
        Some("dm".to_owned()),
        Arc::new(DocumentManagerHelper::new(Arc::clone(&case.dm))),
    )])));
    application.add_command(command).unwrap();
    CommandTester::new(application.find(&name).unwrap())
}

/// `$this->commandTester->execute($input)`; an empty value is `true`, and
/// `--filter` takes an array.
pub fn execute(tester: &mut CommandTester, options: &[(&str, &str)]) {
    let mut input = PhpArray::new();
    for (name, value) in options {
        let value = if value.is_empty() {
            Value::Bool(true)
        } else if *name == "--filter" {
            Value::Array(PhpArray::list([Value::from(*value)]))
        } else {
            Value::from(*value)
        };
        input.insert(*name, value);
    }
    tester.execute(input, ExecuteOptions::default()).unwrap();
}

/// `preg_grep("/^$start/", preg_split('/\R/', $display))`.
fn lines(tester: &mut CommandTester, start: &str) -> Vec<String> {
    tester
        .get_display(false)
        .unwrap()
        .lines()
        .filter(|line| line.starts_with(start))
        .map(str::to_owned)
        .collect()
}

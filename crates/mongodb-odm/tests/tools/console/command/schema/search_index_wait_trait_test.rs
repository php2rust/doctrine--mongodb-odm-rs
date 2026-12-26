//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/Console/Command/Schema/SearchIndexWaitTraitTest.php

use std::iter;

use php2rs_compatibility_tools::value::Value;
use php2rs_doctrine_mongodb_odm::tools::console::command::schema::search_index_wait_trait::get_wait_time_ms_from_input;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_definition::{InputDefinition, Item};
use symfony_console::input::input_option::{InputOption, Shortcut, VALUE_OPTIONAL};

/// `getWaitTimeMs(createInput($tokens))`.
fn get_wait_time_ms(tokens: &[&str]) -> Result<Option<i64>> {
    let option = InputOption::new(
        "wait",
        Shortcut::None,
        Some(VALUE_OPTIONAL),
        "",
        Value::Bool(false),
        SuggestedValues::None,
    )?;
    let definition = InputDefinition::new(vec![Item::Option(option)])?;
    let argv: Vec<&str> = iter::once("command")
        .chain(tokens.iter().copied())
        .collect();
    get_wait_time_ms_from_input(&Input::argv(&argv, Some(definition))?)
}

#[test]
fn testWaitOptionNotPassed() {
    assert_eq!(get_wait_time_ms(&[]).unwrap(), None);
}

#[test]
fn testWaitOptionWithoutValueUsesDefaultTimeout() {
    assert_eq!(get_wait_time_ms(&["--wait"]).unwrap(), Some(300_000));
}

#[test]
fn testWaitOptionWithValidValue() {
    for (value, expected) in [
        ("5000", 5000),
        ("30 seconds", 30_000),
        ("1minute", 60_000),
        ("1 hour", 3_600_000),
    ] {
        let token = format!("--wait={value}");
        assert_eq!(
            get_wait_time_ms(&[&token]).unwrap(),
            Some(expected),
            "{value}"
        );
    }
}

#[test]
fn testWaitOptionWithInvalidValueThrows() {
    for value in ["0", "-100", "not-a-duration"] {
        let token = format!("--wait={value}");
        assert!(
            matches!(
                get_wait_time_ms(&[&token]),
                Err(ConsoleError::InvalidOption(_))
            ),
            "{value}"
        );
    }
}

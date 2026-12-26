//! `Doctrine\ODM\MongoDB\Tools\Console\Command\Schema\SearchIndexWaitTrait`:
//! the `--wait` option.
//!
//! The port maps no search index, so there is never one to wait for.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/Schema/SearchIndexWaitTrait.php

use php2rs_compatibility_tools::value::{Value, dateparse, numeric, ops};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;

/// `getWaitTimeMsFromInput($input)`: the search index wait time in
/// milliseconds, or `None` when `--wait` was not passed.
///
/// The option is an integer number of milliseconds or a duration as
/// `strtotime()` reads it; 5 minutes without a value.
pub fn get_wait_time_ms_from_input(input: &Input) -> Result<Option<i64>> {
    if !input.has_option("wait") {
        return Ok(None);
    }
    let value = input.get_option("wait")?;
    let text = match &value {
        Value::Bool(false) => return Ok(None),
        Value::String(text) if !text.as_bytes().is_empty() => text,
        _ => return Ok(Some(300_000)),
    };
    if numeric::is_numeric(text.as_bytes()) {
        let ms = ops::to_int(&value);
        if ms < 1 {
            return Err(ConsoleError::InvalidOption(
                "The \"--wait\" option must be a positive number of milliseconds.".to_owned(),
            ));
        }
        return Ok(Some(ms));
    }
    let duration = [b"+", text.as_bytes()].concat();
    match dateparse::strtotime(&duration, 0) {
        Ok(Some(seconds)) if seconds > 0 => Ok(Some(seconds * 1000)),
        _ => Err(ConsoleError::InvalidOption(format!(
            "Invalid duration \"{}\" for \"--wait\" option. Use formats like \"30 seconds\", \"1 minute\", \"1 hour\" or a positive integer of milliseconds.",
            text.to_string_lossy()
        ))),
    }
}

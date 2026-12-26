//! `Doctrine\ODM\MongoDB\Tools\Console\Command\Schema\SearchIndexWaitTrait`:
//! the `--wait` option.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/Schema/SearchIndexWaitTrait.php

use php2rs_compatibility_tools::value::{Value, dateparse, numeric, ops};
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::output::output::OutputInterface;

use crate::document_manager::DocumentManager;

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

/// `getClassNamesWithSearchIndexes($documentName)`: the mapped classes that
/// define search indexes, or `document_name` if it does.
fn get_class_names_with_search_indexes(
    dm: &DocumentManager,
    document_name: Option<&str>,
) -> Result<Vec<String>> {
    let factory = dm.get_metadata_factory();
    let classes = match document_name {
        Some(name) => vec![
            factory
                .get_metadata_for(name)
                .map_err(ConsoleError::Thrown)?,
        ],
        None => factory.get_all_metadata().map_err(ConsoleError::Thrown)?,
    };
    Ok(classes
        .iter()
        .filter(|class| class.read().has_search_indexes())
        .map(|class| class.name().to_owned())
        .collect())
}

/// `waitForSearchIndexes($sm, $output, $documentName, $waitTimeMs)`: waits
/// until the search indexes of the class (or of all classes) are queryable.
///
/// It does nothing without a time, or without a search index.
pub fn wait_for_search_indexes(
    dm: &DocumentManager,
    output: &mut dyn OutputInterface,
    document_name: Option<&str>,
    wait_time_ms: Option<i64>,
) -> Result<()> {
    let Some(wait_time_ms) = wait_time_ms else {
        return Ok(());
    };
    let class_names = get_class_names_with_search_indexes(dm, document_name)?;
    if class_names.is_empty() {
        return Ok(());
    }

    let target = document_name.unwrap_or("all classes");

    output.writeln(&format!(
        "Waiting up to <comment>{wait_time_ms} ms</comment> for search indexes to become ready for <info>{target}</info>"
    ))?;

    let class_names: Vec<&str> = class_names.iter().map(String::as_str).collect();
    dm.get_schema_manager()
        .wait_for_search_indexes(Some(&class_names), wait_time_ms, 100)
        .map_err(ConsoleError::Thrown)?;

    output.writeln(&format!(
        "Search indexes are ready for <info>{target}</info>"
    ))
}

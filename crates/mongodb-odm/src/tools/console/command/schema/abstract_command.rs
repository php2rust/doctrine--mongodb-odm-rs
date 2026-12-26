//! `Doctrine\ODM\MongoDB\Tools\Console\Command\Schema\AbstractCommand`:
//! what the schema commands share.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/Schema/AbstractCommand.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager is a shared object"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Value, numeric, ops};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::WriteConcern;
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{self, Shortcut};

use crate::document_manager::DocumentManager;
use crate::tools::console::helper::DocumentManagerHelper;

/// `AbstractCommand::DB`.
pub const DB: &str = "db";
/// `AbstractCommand::COLLECTION`.
pub const COLLECTION: &str = "collection";
/// `AbstractCommand::INDEX`.
pub const INDEX: &str = "index";
/// `AbstractCommand::SEARCH_INDEX`.
pub const SEARCH_INDEX: &str = "search-index";

/// `$this->addOption($name, $shortcut, $mode, $description)`.
pub(super) fn option(
    command: &mut Command,
    name: &str,
    shortcut: Shortcut<'_>,
    mode: i64,
    description: &str,
) -> Result<()> {
    command.add_option(
        name,
        shortcut,
        Some(mode),
        description,
        Value::Null,
        SuggestedValues::None,
    )?;
    Ok(())
}

/// `configure()`: the options of all schema commands.
pub fn configure(command: &mut Command) -> Result<()> {
    for (name, description) in [
        (
            "maxTimeMs",
            "An optional maxTimeMs that will be used for all schema operations.",
        ),
        (
            "w",
            "An optional w option for the write concern that will be used for all schema operations.",
        ),
        (
            "wTimeout",
            "An optional wTimeout option for the write concern that will be used for all schema operations. Using this option without a w option will cause an exception to be thrown.",
        ),
        (
            "journal",
            "An optional journal option for the write concern that will be used for all schema operations. Using this option without a w option will cause an exception to be thrown.",
        ),
    ] {
        option(
            command,
            name,
            Shortcut::None,
            input_option::VALUE_REQUIRED,
            description,
        )?;
    }
    Ok(())
}

/// `getDocumentManager()`: that of the command's `documentManager` helper.
pub fn get_document_manager(command: &Command) -> Result<Arc<DocumentManager>> {
    let helper = command.get_helper(DocumentManagerHelper::NAME)?;
    helper
        .downcast_ref::<DocumentManagerHelper>()
        .map(|helper| Arc::clone(helper.get_document_manager()))
        .ok_or_else(|| {
            ConsoleError::Logic(
                "The \"documentManager\" helper is not a DocumentManagerHelper.".to_owned(),
            )
        })
}

/// `is_string($value) ? (int) $value : null`.
fn int_or_null(value: &Value) -> Option<i64> {
    matches!(value, Value::String(_)).then(|| ops::to_int(value))
}

/// `getMaxTimeMsFromInput($input)`.
pub fn get_max_time_ms_from_input(input: &Input) -> Result<Option<i64>> {
    Ok(int_or_null(&input.get_option("maxTimeMs")?))
}

/// `getWriteConcernFromInput($input)`: the `MongoDB\Driver\WriteConcern`
/// object.
pub fn get_write_concern_from_input(input: &Input) -> Result<Option<Value>> {
    let w = input.get_option("w")?;
    let w_timeout = input.get_option("wTimeout")?;
    let journal = input.get_option("journal")?;
    let Value::String(name) = &w else {
        if !w_timeout.is_null() || !journal.is_null() {
            return Err(ConsoleError::InvalidOption("The \"wTimeout\" or \"journal\" options can only be used when passing a \"w\" option.".to_owned()));
        }
        return Ok(None);
    };
    let w = if numeric::is_numeric(name.as_bytes()) {
        Value::Int(ops::to_int(&w))
    } else {
        w
    };
    let w_timeout = int_or_null(&w_timeout).unwrap_or(0);
    let journal = matches!(journal, Value::String(_)) && journal.is_truthy();
    WriteConcern::new(&w, Some(w_timeout), Some(journal))
        .map(|write_concern| Some(write_concern.object()))
        .map_err(ConsoleError::Thrown)
}

/// The document class of `--class`, when given.
pub(super) fn class_from_input(input: &Input) -> Result<Option<String>> {
    Ok(match input.get_option("class")? {
        Value::String(class) => Some(class.to_string_lossy().into_owned()),
        _ => None,
    })
}

/// The option `--wait`.
pub(super) fn wait_option(command: &mut Command) -> Result<()> {
    command.add_option(
        "wait",
        Shortcut::None,
        Some(input_option::VALUE_OPTIONAL),
        "Wait until search indexes become queryable. Accepts a duration (e.g. \"1minute\", \"1 hour\", \"30 seconds\") or a positive number of milliseconds. Defaults to 5 minutes when passed without a value.",
        Value::Bool(false),
        SuggestedValues::None,
    )?;
    Ok(())
}

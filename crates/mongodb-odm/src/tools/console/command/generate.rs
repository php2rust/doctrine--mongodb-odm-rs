//! What the commands that generate classes share.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "the metadata factory shares the metadata"
)]

use std::fs;
use std::path::Path;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Value, ops};
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{Shortcut, VALUE_IS_ARRAY, VALUE_REQUIRED};
use symfony_console::input::{SuggestedValues, input_argument};
use symfony_console::output::output::OutputInterface;

use crate::document_manager::DocumentManager;
use crate::mapping::class_metadata::ClassMetadata;
use crate::mongodb_exception;
use crate::tools::console::metadata_filter;

/// The option `--filter`.
pub(super) fn filter_option(command: &mut Command) -> Result<()> {
    command.add_option(
        "filter",
        Shortcut::None,
        Some(VALUE_REQUIRED | VALUE_IS_ARRAY),
        "A string pattern used to match documents that should be processed.",
        Value::Null,
        SuggestedValues::None,
    )?;
    Ok(())
}

/// The argument `dest-path`.
pub(super) fn dest_path_argument(command: &mut Command, description: &str) -> Result<()> {
    command.add_argument(
        "dest-path",
        Some(input_argument::OPTIONAL),
        description,
        Value::Null,
        SuggestedValues::None,
    )?;
    Ok(())
}

/// The metadata of the classes that `--filter` selects.
pub(super) fn metadatas(dm: &DocumentManager, input: &Input) -> Result<Vec<Arc<ClassMetadata>>> {
    let filter: Vec<String> = match input.get_option("filter")? {
        Value::Array(filter) => filter.values().map(text).collect::<Result<_>>()?,
        _ => Vec::new(),
    };
    let metadatas = dm
        .get_metadata_factory()
        .get_all_metadata()
        .map_err(ConsoleError::Thrown)?;
    Ok(metadata_filter::filter(metadatas, &filter))
}

fn text(value: &Value) -> Result<String> {
    ops::to_string(value)
        .map(|text| text.to_string_lossy().into_owned())
        .map_err(ConsoleError::Thrown)
}

/// The directory of `dest-path`, or `default`.
pub(super) fn dest_path_from_input(input: &Input, default: Option<&str>) -> Result<String> {
    match input.get_argument("dest-path")? {
        Value::Null => Ok(default.unwrap_or_default().to_owned()),
        path => text(&path),
    }
}

/// The destination directory, made when it does not exist: its real path.
/// `what` is the first word of the messages.
pub(super) fn destination(what: &str, dest_path: &str) -> Result<String> {
    let path = Path::new(dest_path);
    if !path.is_dir() {
        // `mkdir()` that fails gives a warning; the check below throws.
        drop(fs::create_dir_all(path));
    }
    let error = |problem: &str| {
        ConsoleError::Thrown(mongodb_exception::invalid_argument(format!(
            "{what} destination directory '<info>{dest_path}</info>' {problem}."
        )))
    };
    let real = path.canonicalize().map_err(|_| error("does not exist"))?;
    let writable = real
        .metadata()
        .is_ok_and(|metadata| !metadata.permissions().readonly());
    if !writable {
        return Err(error("does not have write permissions"));
    }
    Ok(real.to_string_lossy().into_owned())
}

/// `Processing document "..."`.
pub(super) fn processing(output: &mut dyn OutputInterface, metadata: &ClassMetadata) -> Result<()> {
    output.write(&format!(
        "Processing document \"<info>{}</info>\"\n",
        metadata.name()
    ))
}

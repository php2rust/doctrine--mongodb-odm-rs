//! `Doctrine\ODM\MongoDB\Tools\Console\Command\Schema\CreateCommand`:
//! `odm:schema:create`.
//!
//! Generating proxy classes (`processProxy()`, which no option calls) is
//! not ported.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/Schema/CreateCommand.php

use php2rs_compatibility_tools::value::{Thrown, Value};
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{self, Shortcut};
use symfony_console::output::output::OutputInterface;

use super::abstract_command::{
    self, COLLECTION, INDEX, SEARCH_INDEX, class_from_input, get_document_manager,
    get_max_time_ms_from_input, get_write_concern_from_input, option,
};
use super::search_index_wait_trait::get_wait_time_ms_from_input;
use crate::schema_manager::SchemaManager;

/// `$createOrder`.
const CREATE_ORDER: [&str; 3] = [COLLECTION, INDEX, SEARCH_INDEX];

/// `CreateCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CreateCommand;

impl CreateCommand {
    /// `CreateCommand::class`.
    pub const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\Schema\\CreateCommand";

    /// `new CreateCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

/// `INFLECTIONS[$option]`.
fn inflection(option: &str, single: bool) -> &'static str {
    match (option, single) {
        (COLLECTION, true) => "collection",
        (COLLECTION, false) => "collections",
        (INDEX, true) => "index(es)",
        (INDEX, false) => "indexes",
        (_, true) => "search index(es)",
        (_, false) => "search indexes",
    }
}

/// `process...($sm, ...)` and `processDocument...($sm, $class, ...)`.
fn process(
    sm: &SchemaManager,
    option: &str,
    class: Option<&str>,
    input: &Input,
    background: bool,
) -> Result<()> {
    let max_time_ms = get_max_time_ms_from_input(input)?;
    let write_concern = get_write_concern_from_input(input)?;
    let write_concern = write_concern.as_ref();
    let processed: Result<(), Thrown> = match (option, class) {
        (COLLECTION, Some(class)) => {
            sm.create_document_collection(class, max_time_ms, write_concern)
        }
        (COLLECTION, None) => sm.create_collections(max_time_ms, write_concern),
        (INDEX, Some(class)) => {
            sm.ensure_document_indexes(class, max_time_ms, write_concern, background)
        }
        (INDEX, None) => sm.ensure_indexes(max_time_ms, write_concern, background),
        (_, Some(class)) => sm.create_document_search_indexes(class),
        (_, None) => sm.create_search_indexes(),
    };
    processed.map_err(ConsoleError::Thrown)
}

impl CommandHandler for CreateCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        abstract_command::configure(command)?;
        command.set_name("odm:schema:create")?;
        option(
            command,
            "class",
            Shortcut::One("c"),
            input_option::VALUE_REQUIRED,
            "Document class to process (default: all classes)",
        )?;
        for (name, description) in [
            (COLLECTION, "Create collections"),
            (INDEX, "Create indexes"),
            (SEARCH_INDEX, "Create search indexes"),
            ("skip-search-indexes", "Skip processing of search indexes"),
            (
                "background",
                "Create indexes in background (requires \"index\" option)",
            ),
        ] {
            option(
                command,
                name,
                Shortcut::None,
                input_option::VALUE_NONE,
                description,
            )?;
        }
        command
            .add_option(
                "wait",
                Shortcut::None,
                Some(input_option::VALUE_OPTIONAL),
                "Wait until search indexes become queryable. Accepts a duration (e.g. \"1minute\", \"1 hour\", \"30 seconds\") or a positive number of milliseconds. Defaults to 5 minutes when passed without a value.",
                Value::Bool(false),
                SuggestedValues::None,
            )?
            .set_description("Create databases, collections and indexes for your documents");
        Ok(())
    }

    fn overrides_execute(&self) -> bool {
        true
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let mut create = Vec::new();
        for option in CREATE_ORDER {
            if input.get_option(option)?.is_truthy() {
                create.push(option);
            }
        }
        // Default to the full creation order if no options were specified
        if create.is_empty() {
            create = CREATE_ORDER.to_vec();
        }

        let class = class_from_input(input)?;
        let background = input.get_option("background")?.is_truthy();
        get_wait_time_ms_from_input(input)?;

        let dm = get_document_manager(command)?;
        let sm = dm.get_schema_manager();
        let mut is_errored = false;

        for option in create {
            if option == SEARCH_INDEX && input.get_option("skip-search-indexes")?.is_truthy() {
                continue;
            }
            let done = process(sm, option, class.as_deref(), input, background).and_then(|()| {
                output.writeln(&format!(
                    "Created <comment>{}</comment> for <info>{}</info>",
                    inflection(option, class.is_some()),
                    class.as_deref().unwrap_or("all classes")
                ))
            });
            if let Err(e) = done {
                output.writeln(&format!("<error>{}</error>", e.message()))?;
                is_errored = true;
            }
        }

        Ok(if is_errored { 255 } else { 0 })
    }
}

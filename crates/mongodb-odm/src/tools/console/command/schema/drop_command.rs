//! `Doctrine\ODM\MongoDB\Tools\Console\Command\Schema\DropCommand`:
//! `odm:schema:drop`.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/Schema/DropCommand.php

use php2rs_compatibility_tools::value::Thrown;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{self, Shortcut};
use symfony_console::output::output::OutputInterface;

use super::abstract_command::{
    self, COLLECTION, DB, INDEX, SEARCH_INDEX, class_from_input, get_document_manager,
    get_max_time_ms_from_input, get_write_concern_from_input, option,
};
use crate::schema_manager::SchemaManager;

/// `$dropOrder`.
const DROP_ORDER: [&str; 4] = [SEARCH_INDEX, INDEX, COLLECTION, DB];

/// `DropCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DropCommand;

impl DropCommand {
    /// `DropCommand::class`.
    pub const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\Schema\\DropCommand";

    /// `new DropCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

/// `INFLECTIONS[$option]`.
fn inflection(option: &str, single: bool) -> &'static str {
    match (option, single) {
        (DB, true) => "database",
        (DB, false) => "databases",
        (COLLECTION, true) => "collection",
        (COLLECTION, false) => "collections",
        (INDEX, true) => "index(es)",
        (INDEX, false) => "indexes",
        (_, true) => "search index(es)",
        (_, false) => "search indexes",
    }
}

/// `process...($sm, ...)` and `processDocument...($sm, $class, ...)`.
fn process(sm: &SchemaManager, option: &str, class: Option<&str>, input: &Input) -> Result<()> {
    let max_time_ms = get_max_time_ms_from_input(input)?;
    let write_concern = get_write_concern_from_input(input)?;
    let write_concern = write_concern.as_ref();
    let processed: Result<(), Thrown> = match (option, class) {
        (DB, Some(class)) => sm.drop_document_database(class, max_time_ms, write_concern),
        (DB, None) => sm.drop_databases(max_time_ms, write_concern),
        (COLLECTION, Some(class)) => sm.drop_document_collection(class, max_time_ms, write_concern),
        (COLLECTION, None) => sm.drop_collections(max_time_ms, write_concern),
        (INDEX, Some(class)) => sm.delete_document_indexes(class, max_time_ms, write_concern),
        (INDEX, None) => sm.delete_indexes(max_time_ms, write_concern),
        (_, Some(class)) => sm.delete_document_search_indexes(class),
        (_, None) => sm.delete_search_indexes(),
    };
    processed.map_err(ConsoleError::Thrown)
}

impl CommandHandler for DropCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        abstract_command::configure(command)?;
        command.set_name("odm:schema:drop")?;
        option(
            command,
            "class",
            Shortcut::One("c"),
            input_option::VALUE_REQUIRED,
            "Document class to process (default: all classes)",
        )?;
        for (name, description) in [
            (DB, "Drop databases"),
            (COLLECTION, "Drop collections"),
            (INDEX, "Drop indexes"),
            (SEARCH_INDEX, "Drop search indexes"),
            ("skip-search-indexes", "Skip processing of search indexes"),
        ] {
            option(
                command,
                name,
                Shortcut::None,
                input_option::VALUE_NONE,
                description,
            )?;
        }
        command.set_description("Drop databases, collections and indexes for your documents");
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
        let mut drop = Vec::new();
        for option in DROP_ORDER {
            if input.get_option(option)?.is_truthy() {
                drop.push(option);
            }
        }
        let class = class_from_input(input)?;

        // Default to the full drop order if no options were specified. When
        // --class is used, exclude DB from the default because MongoDB cannot
        // drop only a single class's part of a database: dropping the database
        // would also remove unrelated collections. Users who really want that
        // behavior must pass --db explicitly.
        if drop.is_empty() {
            drop.extend(
                DROP_ORDER
                    .iter()
                    .filter(|option| class.is_none() || **option != DB),
            );
        }

        let dm = get_document_manager(command)?;
        let sm = dm.get_schema_manager();
        let mut is_errored = false;

        for option in drop {
            if option == SEARCH_INDEX && input.get_option("skip-search-indexes")?.is_truthy() {
                continue;
            }
            let done = process(sm, option, class.as_deref(), input).and_then(|()| {
                output.writeln(&format!(
                    "Dropped <comment>{}</comment> for <info>{}</info>",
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

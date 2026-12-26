//! `Doctrine\ODM\MongoDB\Tools\Console\Command\Schema\UpdateCommand`:
//! `odm:schema:update`.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/Schema/UpdateCommand.php

use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{self, Shortcut};
use symfony_console::output::output::OutputInterface;

use super::abstract_command::{
    self, class_from_input, get_document_manager, get_max_time_ms_from_input,
    get_write_concern_from_input, option, wait_option,
};
use super::search_index_wait_trait::{get_wait_time_ms_from_input, wait_for_search_indexes};
use crate::document_manager::DocumentManager;

/// `UpdateCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct UpdateCommand;

impl UpdateCommand {
    /// `UpdateCommand::class`.
    pub const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\Schema\\UpdateCommand";

    /// `new UpdateCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

/// What `--disable-validators`, `--skip-search-indexes` and `--wait` say.
#[expect(clippy::struct_excessive_bools, reason = "one for each option")]
struct Updates {
    validators: bool,
    search_indexes: bool,
    wait_time_ms: Option<i64>,
}

fn update(
    dm: &DocumentManager,
    class: Option<&str>,
    updates: &Updates,
    input: &Input,
    output: &mut dyn OutputInterface,
) -> Result<()> {
    let sm = dm.get_schema_manager();
    let target = class.unwrap_or("all classes");
    let max_time_ms = get_max_time_ms_from_input(input)?;
    let write_concern = get_write_concern_from_input(input)?;
    let write_concern = write_concern.as_ref();

    class
        .map_or_else(
            || sm.update_indexes(max_time_ms, write_concern),
            |class| sm.update_document_indexes(class, max_time_ms, write_concern),
        )
        .map_err(ConsoleError::Thrown)?;
    let name = if class.is_some() {
        "index(es)"
    } else {
        "indexes"
    };
    output.writeln(&format!(
        "Updated <comment>{name}</comment> for <info>{target}</info>"
    ))?;

    if updates.validators {
        class
            .map_or_else(
                || sm.update_validators(max_time_ms, write_concern),
                |class| sm.update_document_validator(class, max_time_ms, write_concern),
            )
            .map_err(ConsoleError::Thrown)?;
        output.writeln(&format!(
            "Updated <comment>validation</comment> for <info>{target}</info>"
        ))?;
    }

    if updates.search_indexes {
        class
            .map_or_else(
                || sm.update_search_indexes(),
                |class| sm.update_document_search_indexes(class),
            )
            .map_err(ConsoleError::Thrown)?;
        output.writeln(&format!(
            "Updated <comment>search {name}</comment> for <info>{target}</info>"
        ))?;

        wait_for_search_indexes(dm, output, class, updates.wait_time_ms)?;
    }
    Ok(())
}

impl CommandHandler for UpdateCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        abstract_command::configure(command)?;
        command.set_name("odm:schema:update")?;
        option(
            command,
            "class",
            Shortcut::One("c"),
            input_option::VALUE_OPTIONAL,
            "Document class to process (default: all classes)",
        )?;
        for (name, description) in [
            ("skip-search-indexes", "Skip processing of search indexes"),
            (
                "disable-validators",
                "Do not update database-level validation rules",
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
        wait_option(command)?;
        command.set_description("Update indexes and validation rules for your documents");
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
        let class = class_from_input(input)?;
        let updates = Updates {
            validators: !input.get_option("disable-validators")?.is_truthy(),
            search_indexes: !input.get_option("skip-search-indexes")?.is_truthy(),
            wait_time_ms: get_wait_time_ms_from_input(input)?,
        };

        let dm = get_document_manager(command)?;
        if let Err(e) = update(&dm, class.as_deref(), &updates, input, output) {
            output.writeln(&format!("<error>{}</error>", e.message()))?;
            return Ok(255);
        }

        Ok(0)
    }
}

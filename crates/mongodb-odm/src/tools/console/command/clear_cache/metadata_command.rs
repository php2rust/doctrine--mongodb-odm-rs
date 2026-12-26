//! `Doctrine\ODM\MongoDB\Tools\Console\Command\ClearCache\MetadataCommand`:
//! `odm:clear-cache:metadata`.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/ClearCache/MetadataCommand.php

use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::output::output::OutputInterface;

use crate::mongodb_exception;
use crate::tools::console::command::schema::abstract_command::get_document_manager;

const HELP: &str = "Clear all metadata cache of the various cache drivers.";

/// `MetadataCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MetadataCommand;

impl MetadataCommand {
    /// `MetadataCommand::class`.
    pub const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\ClearCache\\MetadataCommand";

    /// `new MetadataCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for MetadataCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("odm:clear-cache:metadata")?
            .set_description(HELP)
            .set_help(HELP);
        Ok(())
    }

    fn overrides_execute(&self) -> bool {
        true
    }

    fn execute(
        &mut self,
        command: &mut Command,
        _input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let dm = get_document_manager(command)?;

        let Some(cache_driver) = dm.get_configuration().get_metadata_cache() else {
            return Err(ConsoleError::Thrown(mongodb_exception::invalid_argument(
                "No Metadata cache driver is configured on given DocumentManager.",
            )));
        };

        output.write("Clearing ALL Metadata cache entries\n")?;

        if cache_driver.clear() {
            output.write("The cache entries were successfully deleted.\n")?;
        } else {
            output.write("No entries to be deleted.\n")?;
        }

        Ok(0)
    }
}

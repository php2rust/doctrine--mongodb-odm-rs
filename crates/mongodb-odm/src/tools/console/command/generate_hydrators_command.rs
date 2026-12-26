//! `Doctrine\ODM\MongoDB\Tools\Console\Command\GenerateHydratorsCommand`:
//! `odm:generate:hydrators`.
//!
//! The port needs no generated classes: the command checks the directory
//! and writes the messages, but no files.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/GenerateHydratorsCommand.php

use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::Result;
use symfony_console::input::input::Input;
use symfony_console::output::output::OutputInterface;

use super::generate;
use super::schema::abstract_command::get_document_manager;

/// `GenerateHydratorsCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct GenerateHydratorsCommand;

impl GenerateHydratorsCommand {
    /// `GenerateHydratorsCommand::class`.
    pub const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\GenerateHydratorsCommand";

    /// `new GenerateHydratorsCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for GenerateHydratorsCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("odm:generate:hydrators")?
            .set_description("Generates hydrator classes for document classes.")
            .set_help("Generates hydrator classes for document classes.");
        generate::filter_option(command)?;
        generate::dest_path_argument(
            command,
            "The path to generate your hydrator classes. If none is provided, it will attempt to grab from configuration.",
        )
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
        let dm = get_document_manager(command)?;
        let metadatas = generate::metadatas(&dm, input)?;
        let configuration = dm.get_configuration();
        let dest_path = generate::dest_path_from_input(input, configuration.get_hydrator_dir())?;
        let dest_path = generate::destination("Hydrators", &dest_path)?;

        if metadatas.is_empty() {
            output.write("No Metadata Classes to process.\n")?;
            return Ok(0);
        }

        for metadata in &metadatas {
            generate::processing(output, metadata)?;
        }

        // Outputting information message
        output.write(&format!(
            "\nHydrator classes generated to \"<info>{dest_path}</info>\"\n"
        ))?;
        Ok(0)
    }
}

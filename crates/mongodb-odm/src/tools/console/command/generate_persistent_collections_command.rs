//! `Doctrine\ODM\MongoDB\Tools\Console\Command\GeneratePersistentCollectionsCommand`:
//! `odm:generate:persistent-collections`.
//!
//! The port needs no generated classes: the command checks the directory
//! and writes the messages, but no files.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/GeneratePersistentCollectionsCommand.php

use php2rs_doctrine_persistence::mapping::ClassMetadata as _;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::output::output::OutputInterface;

use super::generate;
use super::schema::abstract_command::get_document_manager;
use crate::util;

/// `GeneratePersistentCollectionsCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct GeneratePersistentCollectionsCommand;

impl GeneratePersistentCollectionsCommand {
    /// `GeneratePersistentCollectionsCommand::class`.
    pub const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\GeneratePersistentCollectionsCommand";

    /// `new GeneratePersistentCollectionsCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for GeneratePersistentCollectionsCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("odm:generate:persistent-collections")?
            .set_description("Generates persistent collection classes for custom collections.")
            .set_help("Generates persistent collection classes for custom collections.");
        generate::filter_option(command)?;
        generate::dest_path_argument(
            command,
            "The path to generate your proxy classes. If none is provided, it will attempt to grab from configuration.",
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
        let dest_path =
            generate::dest_path_from_input(input, configuration.get_persistent_collection_dir())?;
        let dest_path = generate::destination("Persistent collections", &dest_path)?;

        if metadatas.is_empty() {
            output.write("No Metadata Classes to process.\n")?;
            return Ok(0);
        }

        let mut generated = Vec::new();
        for metadata in &metadatas {
            generate::processing(output, metadata)?;
            for field_name in metadata.get_association_names() {
                let mapping = metadata
                    .get_field_mapping(&field_name)
                    .map_err(ConsoleError::Thrown)?;
                let class = util::string(&mapping, "collectionClass").unwrap_or_default();
                if class.is_empty() || generated.contains(&class) {
                    continue;
                }
                output.write(&format!("Generating class for \"<info>{class}</info>\"\n"))?;
                generated.push(class);
            }
        }

        // Outputting information message
        output.write(&format!(
            "\nPersistent collections classes generated to \"<info>{dest_path}</info>\"\n"
        ))?;
        Ok(0)
    }
}

//! `Doctrine\ODM\MongoDB\Tools\Console\Command\GenerateProxiesCommand`:
//! `odm:generate:proxies`.
//!
//! The port needs no generated classes: the command checks the directory
//! and writes the messages, but no files.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/GenerateProxiesCommand.php

use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::output::output::OutputInterface;

use super::generate;
use super::schema::abstract_command::get_document_manager;
use crate::mongodb_exception;

/// `GenerateProxiesCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct GenerateProxiesCommand;

impl GenerateProxiesCommand {
    /// `GenerateProxiesCommand::class`.
    pub const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\GenerateProxiesCommand";

    /// `new GenerateProxiesCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for GenerateProxiesCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("odm:generate:proxies")?
            .set_description("Generates proxy classes for document classes.")
            .set_help("Generates proxy classes for document classes.");
        generate::filter_option(command)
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
        let mut metadatas = generate::metadatas(&dm, input)?;
        metadatas.retain(|class_metadata| {
            let info = class_metadata.read();
            !info.is_embedded_document
                && !info.is_mapped_superclass
                && !info.is_query_result_document
        });
        let configuration = dm.get_configuration();
        let Some(dest_path) = configuration.get_proxy_dir() else {
            return Err(ConsoleError::Thrown(mongodb_exception::proxy_dir_missing()));
        };
        let dest_path = generate::destination("Proxies", dest_path)?;

        if metadatas.is_empty() {
            output.write("No Metadata Classes to process.\n")?;
            return Ok(0);
        }

        for metadata in &metadatas {
            generate::processing(output, metadata)?;
        }

        // Generating Proxies
        dm.get_proxy_factory().generate_proxy_classes(&metadatas);

        // Outputting information message
        output.write(&format!(
            "\nProxy classes generated to \"<info>{dest_path}</info>\"\n"
        ))?;
        Ok(0)
    }
}

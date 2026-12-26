//! `Doctrine\ODM\MongoDB\Tools\Console\Command\Schema\ShardCommand`:
//! `odm:schema:shard`.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/Schema/ShardCommand.php

use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{self, Shortcut};
use symfony_console::output::output::OutputInterface;

use super::abstract_command::{
    self, class_from_input, get_document_manager, get_write_concern_from_input, option,
};
use crate::schema_manager::SchemaManager;

/// `ShardCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ShardCommand;

impl ShardCommand {
    /// `ShardCommand::class`.
    pub const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\Schema\\ShardCommand";

    /// `new ShardCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

/// `processDocumentSharding()` and `processSharding()`.
fn process(sm: &SchemaManager, class: Option<&str>, input: &Input) -> Result<()> {
    let write_concern = get_write_concern_from_input(input)?;
    class
        .map_or_else(
            || sm.ensure_sharding(write_concern.as_ref()),
            |class| sm.ensure_document_sharding(class, write_concern.as_ref()),
        )
        .map_err(ConsoleError::Thrown)
}

impl CommandHandler for ShardCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        abstract_command::configure(command)?;
        command.set_name("odm:schema:shard")?;
        option(
            command,
            "class",
            Shortcut::One("c"),
            input_option::VALUE_OPTIONAL,
            "Document class to process (default: all classes)",
        )?;
        command.set_description("Enable sharding for selected documents");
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
        let dm = get_document_manager(command)?;
        if let Err(e) = process(dm.get_schema_manager(), class.as_deref(), input) {
            output.writeln(&format!("<error>{}</error>", e.message()))?;
            return Ok(255);
        }

        output.writeln(&format!(
            "Enabled sharding for <info>{}</info>",
            class.as_deref().unwrap_or("all classes")
        ))?;
        Ok(0)
    }
}

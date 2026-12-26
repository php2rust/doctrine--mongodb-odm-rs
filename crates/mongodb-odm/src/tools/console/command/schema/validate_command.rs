//! `Doctrine\ODM\MongoDB\Tools\Console\Command\Schema\ValidateCommand`:
//! `odm:schema:validate`.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/Schema/ValidateCommand.php

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::output::output::OutputInterface;

use super::abstract_command::get_document_manager;
use crate::mapping::class_metadata::ClassMetadataInfo;

const HELP: &str = "Validates if document mapping stays the same after serializing into cache.";

/// `ValidateCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ValidateCommand;

impl ValidateCommand {
    /// `ValidateCommand::class`.
    pub const CLASS: &'static str =
        "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\Schema\\ValidateCommand";

    /// `new ValidateCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for ValidateCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("odm:schema:validate")?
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

        let mut errors = 0;
        for meta in dm
            .get_metadata_factory()
            .get_all_metadata()
            .map_err(ConsoleError::Thrown)?
        {
            let cached = meta.read().serialize();
            let restored = ClassMetadataInfo::unserialize(&cached).map_err(ConsoleError::Thrown)?;
            if loose_equals(&Value::Array(cached), &Value::Array(restored.serialize())) {
                continue;
            }

            errors += 1;
            output.writeln(&format!("{} has mapping issues.", meta.name()))?;
        }

        if errors > 0 {
            output.writeln(&format!(
                "<error>{errors} document(s) have mapping issues.</error>"
            ))?;
        } else {
            output.writeln("All documents are OK!")?;
        }

        Ok(if errors > 0 { 255 } else { 0 })
    }
}

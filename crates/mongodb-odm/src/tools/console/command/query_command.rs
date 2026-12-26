//! `Doctrine\ODM\MongoDB\Tools\Console\Command\QueryCommand`:
//! `odm:query`.
//!
//! It needs the feature `query-command`, which adds `symfony/var-dumper`.
//!
//! Upstream: doctrine/mongodb-odm src/Tools/Console/Command/QueryCommand.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, json, numeric, ops};
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{self, Shortcut};
use symfony_console::input::{SuggestedValues, input_argument};
use symfony_console::output::output::OutputInterface;
use symfony_var_dumper::cloner::abstract_cloner::ClonerInterface as _;
use symfony_var_dumper::cloner::var_cloner::VarCloner;
use symfony_var_dumper::dumper::abstract_dumper::DataDumperInterface as _;
use symfony_var_dumper::dumper::cli_dumper::CliDumper;

use super::schema::abstract_command::get_document_manager;
use crate::util;

/// `QueryCommand`.
#[derive(Debug, Clone, Copy, Default)]
pub struct QueryCommand;

impl QueryCommand {
    /// `QueryCommand::class`.
    pub const CLASS: &'static str = "Doctrine\\ODM\\MongoDB\\Tools\\Console\\Command\\QueryCommand";

    /// `new QueryCommand()`: the command with this handler.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

/// The number of `--$name`, when given.
fn number(input: &Input, name: &str) -> Result<Option<i64>> {
    let value = input.get_option(name)?;
    match &value {
        Value::Null => Ok(None),
        Value::String(text) if !numeric::is_numeric(text.as_bytes()) => Err(ConsoleError::Logic(
            format!("Option '{name}' must contain an integer value"),
        )),
        _ => Ok(Some(ops::to_int(&value))),
    }
}

impl CommandHandler for QueryCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("odm:query")?
            .set_description(
                "Query mongodb and inspect the outputted results from your document classes.",
            )
            .set_help("Execute a query and output the results.");
        for (name, description) in [
            ("class", "The class to query."),
            ("query", "The query to execute and output the results for."),
        ] {
            command.add_argument(
                name,
                Some(input_argument::REQUIRED),
                description,
                Value::Null,
                SuggestedValues::None,
            )?;
        }
        for (name, mode, description) in [
            (
                "hydrate",
                input_option::VALUE_NONE,
                "Whether or not to hydrate the results in to document objects.",
            ),
            (
                "skip",
                input_option::VALUE_REQUIRED,
                "The number of documents to skip in the cursor.",
            ),
            (
                "limit",
                input_option::VALUE_REQUIRED,
                "The number of documents to return.",
            ),
        ] {
            command.add_option(
                name,
                Shortcut::None,
                Some(mode),
                description,
                Value::Null,
                SuggestedValues::None,
            )?;
        }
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
        let argument = |name: &str| -> Result<String> {
            util::lossy(&input.get_argument(name)?).map_err(ConsoleError::Thrown)
        };
        let query = argument("query")?;

        let dm = get_document_manager(command)?;
        let mut qb = dm
            .get_repository(&argument("class")?)
            .and_then(|repository| repository.create_query_builder())
            .map_err(ConsoleError::Thrown)?;
        let query = json::decode_object(query.as_bytes(), 512, false).map_err(|error| {
            ConsoleError::Thrown(Thrown::new(
                "JsonException",
                error.to_string(),
                error.code(),
            ))
        })?;
        // `(array) $query`
        qb.set_query_array(match query {
            Value::Array(query) => query,
            Value::Object(query) => query.properties(),
            Value::Null => PhpArray::new(),
            query => PhpArray::list([query]),
        });
        qb.hydrate(input.get_option("hydrate")?.is_truthy());

        if let Some(skip) = number(input, "skip")? {
            qb.skip(skip);
        }
        if let Some(limit) = number(input, "limit")? {
            qb.limit(limit);
        }

        let mut cloner = VarCloner::new(None);
        let mut dumper = CliDumper::new(None, None, 0);

        let results = qb
            .get_query()
            .and_then(|mut query| query.to_array())
            .map_err(ConsoleError::Thrown)?;
        for result in results.values() {
            let dump = dumper
                .dump(&cloner.clone_var(result), true)
                .map_err(ConsoleError::Thrown)?;
            if let Some(dump) = dump {
                output.write(&dump.to_string_lossy())?;
            }
        }

        Ok(0)
    }
}

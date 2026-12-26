//! `Doctrine\ODM\MongoDB\APM`: a logger of the commands that the driver
//! sends.
//!
//! Upstream: doctrine/mongodb-odm src/APM/Command.php src/APM/CommandLogger.php src/APM/CommandLoggerInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "the driver keeps the logger as a subscriber while its caller reads it"
)]

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::monitoring::{
    CommandFailedEvent, CommandStartedEvent, CommandSubscriber, CommandSucceededEvent, Subscriber,
    add_subscriber, remove_subscriber,
};

use crate::mongodb_exception;
use crate::poison::IgnorePoison;

/// The event that ends a command.
#[derive(Debug, Clone)]
enum FinishedEvent {
    Succeeded(CommandSucceededEvent),
    Failed(CommandFailedEvent),
}

/// `Command`: a command that ended.
///
/// `getServer()` has no counterpart: the extension has no such method from
/// version 2.0.
#[derive(Debug, Clone)]
pub struct Command {
    started_event: CommandStartedEvent,
    finished_event: FinishedEvent,
}

impl Command {
    /// `Command::createForSucceededCommand($startedEvent, $succeededEvent)`.
    ///
    /// # Errors
    ///
    /// `LogicException` when the events are of different requests.
    pub fn create_for_succeeded_command(
        started_event: CommandStartedEvent,
        succeeded_event: CommandSucceededEvent,
    ) -> Result<Self, Thrown> {
        check_request_ids(&started_event, &succeeded_event.request_id())?;
        Ok(Self {
            started_event,
            finished_event: FinishedEvent::Succeeded(succeeded_event),
        })
    }

    /// `Command::createForFailedCommand($startedEvent, $failedEvent)`.
    ///
    /// # Errors
    ///
    /// `LogicException` when the events are of different requests.
    pub fn create_for_failed_command(
        started_event: CommandStartedEvent,
        failed_event: CommandFailedEvent,
    ) -> Result<Self, Thrown> {
        check_request_ids(&started_event, &failed_event.request_id())?;
        Ok(Self {
            started_event,
            finished_event: FinishedEvent::Failed(failed_event),
        })
    }

    /// `getCommandName()`.
    pub fn get_command_name(&self) -> &str {
        self.started_event.command_name()
    }

    /// `getCommand()`.
    ///
    /// # Errors
    ///
    /// A value of the command that has no PHP value.
    pub fn get_command(&self) -> Result<Value, Thrown> {
        self.started_event.command()
    }

    /// `getDurationMicros()`.
    pub fn get_duration_micros(&self) -> i64 {
        match &self.finished_event {
            FinishedEvent::Succeeded(event) => event.duration_micros(),
            FinishedEvent::Failed(event) => event.duration_micros(),
        }
    }

    /// `getRequestId()`.
    pub fn get_request_id(&self) -> String {
        self.started_event.request_id()
    }

    /// `getPort()`.
    pub fn get_port(&self) -> i64 {
        match &self.finished_event {
            FinishedEvent::Succeeded(event) => event.port(),
            FinishedEvent::Failed(event) => event.port(),
        }
    }

    /// `getHost()`.
    pub fn get_host(&self) -> String {
        match &self.finished_event {
            FinishedEvent::Succeeded(event) => event.host(),
            FinishedEvent::Failed(event) => event.host(),
        }
    }

    /// `getReply()`.
    ///
    /// # Errors
    ///
    /// A value of the reply that has no PHP value.
    pub fn get_reply(&self) -> Result<Value, Thrown> {
        match &self.finished_event {
            FinishedEvent::Succeeded(event) => event.reply(),
            FinishedEvent::Failed(event) => event.reply(),
        }
    }

    /// `getError()`: of a command that failed.
    pub fn get_error(&self) -> Option<Thrown> {
        match &self.finished_event {
            FinishedEvent::Succeeded(_) => None,
            FinishedEvent::Failed(event) => Some(event.error()),
        }
    }
}

fn check_request_ids(
    started_event: &CommandStartedEvent,
    finished_request_id: &str,
) -> Result<(), Thrown> {
    if started_event.request_id() == finished_request_id {
        return Ok(());
    }
    Err(mongodb_exception::logic(
        "Cannot create APM command for events with different request IDs",
    ))
}

#[derive(Debug, Default)]
struct State {
    commands: Vec<Command>,
    started_commands: HashMap<String, CommandStartedEvent>,
    subscriber: Option<Registered>,
}

/// The subscriber that the driver has.
struct Registered(Subscriber);

impl fmt::Debug for Registered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Registered")
    }
}

/// `CommandLogger`. Its clones are the same logger.
#[derive(Debug, Clone, Default)]
pub struct CommandLogger(Arc<Mutex<State>>);

impl CommandLogger {
    /// `new CommandLogger()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `register()`: the logger gets the events of the commands of this
    /// thread.
    pub fn register(&self) {
        let mut state = self.0.lock().ignore_poison();
        if state.subscriber.is_some() {
            return;
        }
        let subscriber: Subscriber = Arc::new(self.clone());
        add_subscriber(subscriber.clone());
        state.subscriber = Some(Registered(subscriber));
    }

    /// `unregister()`.
    pub fn unregister(&self) {
        let subscriber = self.0.lock().ignore_poison().subscriber.take();
        if let Some(Registered(subscriber)) = subscriber {
            remove_subscriber(&subscriber);
        }
    }

    /// `clear()`.
    pub fn clear(&self) {
        self.0.lock().ignore_poison().commands.clear();
    }

    /// `count()`.
    pub fn count(&self) -> usize {
        self.0.lock().ignore_poison().commands.len()
    }

    /// `getAll()`.
    pub fn get_all(&self) -> Vec<Command> {
        self.0.lock().ignore_poison().commands.clone()
    }

    fn log(
        &self,
        request_id: &str,
        command: impl FnOnce(CommandStartedEvent) -> Result<Command, Thrown>,
    ) -> Result<(), Thrown> {
        let mut state = self.0.lock().ignore_poison();
        if let Some(started_event) = state.started_commands.remove(request_id) {
            state.commands.push(command(started_event)?);
            drop(state);
        }
        Ok(())
    }
}

impl CommandSubscriber for CommandLogger {
    fn command_started(&self, event: &CommandStartedEvent) -> Result<(), Thrown> {
        self.0
            .lock()
            .ignore_poison()
            .started_commands
            .insert(event.request_id(), event.clone());
        Ok(())
    }

    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        self.log(&event.request_id(), |started_event| {
            Command::create_for_succeeded_command(started_event, event.clone())
        })
    }

    fn command_failed(&self, event: &CommandFailedEvent) -> Result<(), Thrown> {
        self.log(&event.request_id(), |started_event| {
            Command::create_for_failed_command(started_event, event.clone())
        })
    }
}

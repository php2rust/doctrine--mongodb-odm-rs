//! Symfony's console, for the tests of the commands: `CommandTester` makes
//! the real application, with the command and the helper of the document
//! manager, when it executes.
//!
//! Upstream: none

use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::object::GenericObject;
use php2rs_compatibility_tools::value::{Key, PhpObject};
use php2rs_doctrine_mongodb_odm::DocumentManager;
use php2rs_doctrine_mongodb_odm::tools::console::command::schema::{
    CreateCommand, DropCommand, UpdateCommand,
};
use php2rs_doctrine_mongodb_odm::tools::console::helper::DocumentManagerHelper;
use symfony_console::application::Application;
use symfony_console::helper::helper_set::HelperSet;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};

use super::objects::native;
use super::{Php, PhpArray, R, ToValue, Value, text};

const CONSOLE: &str = "Symfony\\Component\\Console\\";
const TOOLS: &str = "Doctrine\\ODM\\MongoDB\\Tools\\Console\\";

/// `new $class(...$arguments)`.
pub fn new(class: &str, a: &[Value]) -> Option<R> {
    let object = |name: &str, value: Value| {
        let properties = PhpArray::from_iter([(name, value)]);
        Some(Ok(Value::new_object(GenericObject::new(class, properties))))
    };
    if let Some(name) = class.strip_prefix(TOOLS) {
        return match name {
            "Helper\\DocumentManagerHelper" => object("dm", a[0].clone()),
            _ if name.starts_with("Command\\") => object("class", class.to_value()),
            _ => None,
        };
    }
    match class.strip_prefix(CONSOLE)? {
        "Helper\\HelperSet" => object("helpers", a[0].clone()),
        "Application" => Some(Ok(Value::new_object(App::default()))),
        "Tester\\CommandTester" => {
            let found = a[0].object().downcast_ref::<Found>().unwrap();
            Some(Ok(Value::new_object(Tester {
                found: found.clone(),
                display: Mutex::default(),
            })))
        }
        _ => None,
    }
}

/// `Application`: what the tests give it.
#[derive(Debug, Default)]
struct App {
    helpers: Mutex<Value>,
    commands: Mutex<Vec<String>>,
}

impl PhpObject for App {
    fn class(&self) -> &'static str {
        "Symfony\\Component\\Console\\Application"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, a: &[Value]) -> Option<R> {
        match name {
            "setHelperSet" => *self.helpers.lock().unwrap() = a[0].clone(),
            "addCommands" => {
                for (_, command) in a[0].each().unwrap() {
                    let class = text(
                        &command
                            .object()
                            .properties()
                            .get(&Key::from("class"))
                            .unwrap(),
                    );
                    self.commands.lock().unwrap().push(class);
                }
            }
            "find" => {
                let helpers = self.helpers.lock().unwrap().object().properties();
                return Some(Ok(Value::new_object(Found {
                    dm: helpers
                        .get(&Key::from("helpers"))
                        .unwrap()
                        .at("dm")
                        .unwrap()
                        .object()
                        .properties()
                        .get(&Key::from("dm"))
                        .unwrap()
                        .clone(),
                    class: self.commands.lock().unwrap()[0].clone(),
                    name: text(&a[0]),
                })));
            }
            _ => return None,
        }
        Some(Ok(Value::Null))
    }
}

/// `$application->find($name)`.
#[derive(Debug, Clone)]
struct Found {
    dm: Value,
    class: String,
    name: String,
}

impl PhpObject for Found {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

#[derive(Debug)]
struct Tester {
    found: Found,
    display: Mutex<String>,
}

impl PhpObject for Tester {
    fn class(&self) -> &'static str {
        "Symfony\\Component\\Console\\Tester\\CommandTester"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, a: &[Value]) -> Option<R> {
        match name {
            "execute" => {
                let Value::Array(input) = &a[0] else {
                    panic!("{:?}", a[0]);
                };
                let command = match self.found.class.rsplit('\\').next().unwrap() {
                    "CreateCommand" => CreateCommand::command(),
                    "DropCommand" => DropCommand::command(),
                    "UpdateCommand" => UpdateCommand::command(),
                    other => panic!("the command {other}"),
                };
                let dm = native::<Arc<DocumentManager>>(&self.found.dm).unwrap();
                let mut application = Application::new("Doctrine MongoDB ODM", "UNKNOWN");
                application.set_helper_set(Arc::new(HelperSet::new(vec![(
                    Some("dm".to_owned()),
                    Arc::new(DocumentManagerHelper::new(dm.clone())),
                )])));
                application.add_command(command.unwrap()).unwrap();
                let mut tester = CommandTester::new(application.find(&self.found.name).unwrap());
                let status = tester
                    .execute(input.clone(), ExecuteOptions::default())
                    .unwrap();
                *self.display.lock().unwrap() = tester.get_display(false).unwrap();
                Some(Ok(status.to_value()))
            }
            "getDisplay" => Some(Ok(self.display.lock().unwrap().to_value())),
            _ => None,
        }
    }
}

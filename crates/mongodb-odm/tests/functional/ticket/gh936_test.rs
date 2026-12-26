//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH936Test.php

use std::any::Any;
use std::sync::{Arc, Mutex, Once};

use php2rs_compatibility_tools::value::{Object, Value};
use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError};
use php2rs_doctrine_mongodb_odm::event::{self, LifecycleEventArgs};
use php2rs_doctrine_mongodb_odm::mapping::attributes::Id;

use crate::documents::{document, property, reference};
use crate::require_server;
use crate::support::{TestCase, flush_and_clear, get, is_lazy_object, new_object, object, set};

const DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH936Document";

#[derive(Default)]
struct Gh936Listener {
    removed: Mutex<Vec<Object>>,
}

impl EventListener for Gh936Listener {
    fn call(&self, _event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        let args = (event_args as &dyn Any)
            .downcast_ref::<LifecycleEventArgs>()
            .expect("LifecycleEventArgs");
        self.removed
            .lock()
            .unwrap()
            .push(args.get_document().clone());
        Ok(())
    }
}

/// `new GH936Document($ref)`.
fn new_document(reference: Option<&Object>) -> Object {
    let document = new_object(DOCUMENT);
    if let Some(reference) = reference {
        set(&document, "ref", Value::Object(reference.clone()));
    }
    document
}

#[test]
fn testRemoveCascadesThroughProxyDocuments() {
    static ONCE: Once = Once::new();
    require_server!();
    ONCE.call_once(|| {
        document(
            DOCUMENT,
            vec![
                property("id", Id::default()),
                property("ref", reference(DOCUMENT, "dbRef", &["persist", "remove"])),
            ],
        );
    });
    let t = TestCase::new(
        "GH936Test::testRemoveCascadesThroughProxyDocuments",
        &[DOCUMENT],
    );
    let listener = Arc::new(Gh936Listener::default());
    let events = t.dm.get_event_manager();
    events.add_event_listener(
        &[event::POST_REMOVE],
        Arc::clone(&listener) as Arc<dyn EventListener>,
    );

    let baz = new_document(None);
    let bar = new_document(Some(&baz));
    let foo = new_document(Some(&bar));

    t.dm.persist(&foo).unwrap();
    flush_and_clear(&t);

    let find = |document: &Object| t.dm.find(DOCUMENT, &get(document, "id")).unwrap();
    let foo = find(&foo).expect("the document");

    assert!(is_lazy_object(object(&get(&foo, "ref"))));

    t.dm.remove(&foo).unwrap();
    t.dm.flush().unwrap();

    assert_eq!(3, listener.removed.lock().unwrap().len());
    assert!(find(&foo).is_none());
    assert!(find(&bar).is_none());
    assert!(find(&baz).is_none());
}

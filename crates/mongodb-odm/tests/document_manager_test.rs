//! Upstream: doctrine/mongodb-odm tests/Tests/DocumentManagerTest.php

use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_doctrine_event_manager::{
    EventArgs, EventListener, EventManager, EventManagerInterface, ListenerError,
};
use php2rs_doctrine_mongodb_odm::document_manager::document_manager_of;
use php2rs_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, Id, ReferenceOne,
};
use php2rs_doctrine_mongodb_odm::{DocumentManager, event};

use crate::documents::{self, USER};
use crate::support::{TestCase, declare, thrown};

const REFERENCE_STORE_AS_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ReferenceStoreAsDocument";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let reference = |store_as: &str| {
            let mut reference = ReferenceOne::target(USER);
            store_as.clone_into(&mut reference.0.store_as);
            reference.into()
        };
        declare(
            REFERENCE_STORE_AS_DOCUMENT,
            None,
            &["id", "ref1", "ref2", "ref3", "ref4"],
            ClassAttributes::new(REFERENCE_STORE_AS_DOCUMENT)
                .class(Document::default())
                .property("id", [Id::default().into()])
                .property("ref1", [reference("id")])
                .property("ref2", [reference("dbRef")])
                .property("ref3", [reference("dbRefWithDb")])
                .property("ref4", [reference("ref")]),
        );
    });
    documents::test_case(test, &[REFERENCE_STORE_AS_DOCUMENT])
}

/// `$manager instanceof DocumentManager` for a persistence manager.
#[test]
fn document_manager_of_an_object_manager() {
    let t = setup("DocumentManagerTest::document_manager_of_an_object_manager");
    let dm = document_manager_of(t.dm.clone()).expect("a document manager");
    assert!(Arc::ptr_eq(&dm, &t.dm));
}

/// A listener that does nothing.
struct NoOpListener;

impl EventListener for NoOpListener {
    fn call(&self, _event_name: &str, _event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        Ok(())
    }
}

/// Document managers created with one event manager share its listeners.
#[test]
fn a_given_event_manager_is_shared() {
    let t = setup("DocumentManagerTest::shared_event_manager");
    let events: Arc<dyn EventManagerInterface> = Arc::new(EventManager::new());
    let [first, second] = [(); 2].map(|()| {
        let client = t.dm.get_client().clone();
        DocumentManager::create(Some(client), None, Some(Arc::clone(&events)))
            .expect("a document manager")
    });
    first
        .get_event_manager()
        .add_event_listener(&[event::POST_LOAD], Arc::new(NoOpListener));
    assert!(second.get_event_manager().has_listeners(event::POST_LOAD));
    assert!(events.has_listeners(event::POST_LOAD));
}

/// `testAffectedByErrorIfClosedException` without `merge`, which is not
/// ported.
#[test]
fn methods_of_a_closed_document_manager_throw() {
    for method in ["flush", "persist", "remove", "refresh"] {
        let t = setup("closed_document_manager");
        t.dm.close().unwrap();
        let Value::Object(object) = StdClass::object(PhpArray::new()) else {
            unreachable!();
        };
        let result = match method {
            "flush" => t.dm.flush(),
            "persist" => t.dm.persist(&object),
            "remove" => t.dm.remove(&object),
            _ => t.dm.refresh(&object),
        };
        let (class, message) = thrown(result);
        assert_eq!(
            "Doctrine\\ODM\\MongoDB\\MongoDBException", class,
            "{method}"
        );
        assert!(message.contains("closed"), "{method}: {message}");
    }
}

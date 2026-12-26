//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM81Test.php

use std::sync::Once;

use php2rs_compatibility_tools::value::{Object, Value};
use php2rs_doctrine_mongodb_odm::mapping::attributes::{EmbedMany, Id};

use crate::array_collection::array_collection;
use crate::documents::{document, embedded_document, property, reference, string};
use crate::require_server;
use crate::support::{TestCase, assert_same, flush_and_clear, get, index, new_object, object, set};

const DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM81TestDocument";
const EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM81TestEmbeddedDocument";

fn setup(test: &str) -> TestCase {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        document(
            DOCUMENT,
            vec![
                property("id", Id::default()),
                string("name"),
                property("embeddedDocuments", EmbedMany::target(EMBEDDED_DOCUMENT)),
            ],
        );
        embedded_document(
            EMBEDDED_DOCUMENT,
            vec![
                string("message"),
                property("refTodocument1", reference(DOCUMENT, "dbRef", &[])),
                property("refTodocument2", reference(DOCUMENT, "dbRef", &[])),
            ],
        );
    });
    TestCase::new(test, &[DOCUMENT, EMBEDDED_DOCUMENT])
}

fn named(name: &str) -> Object {
    let document = new_object(DOCUMENT);
    set(&document, "name", name);
    document
}

/// `$document->getEmbeddedDocuments()->get(0)->getRefTodocument1()`.
fn first_reference(document: &Object) -> Value {
    let embedded = index(&get(document, "embeddedDocuments"), 0);
    get(object(&embedded), "refTodocument1")
}

#[test]
fn testDocumentIdWithSameProxyId() {
    require_server!();
    let t = setup("MODM81Test::testDocumentIdWithSameProxyId");
    let dm = &t.dm;
    let doc1 = named("Document1");
    let doc2 = named("Document2");

    dm.persist(&doc1).unwrap();
    dm.persist(&doc2).unwrap();
    dm.flush().unwrap();

    let embedded = new_object(EMBEDDED_DOCUMENT);
    set(&embedded, "refTodocument1", Value::Object(doc1.clone()));
    set(&embedded, "refTodocument2", Value::Object(doc2.clone()));
    set(&embedded, "message", "Test1");
    for document in [&doc1, &doc2] {
        let documents = array_collection([Value::Object(embedded.clone())]);
        set(document, "embeddedDocuments", documents);
    }

    flush_and_clear(&t);

    let id = get(&doc1, "id");
    let find = || dm.find(DOCUMENT, &id).unwrap().expect("the document");
    let doc1 = find();
    set(&doc1, "name", "Document1Change");

    assert_same(&doc1, object(&first_reference(&doc1)));

    flush_and_clear(&t);

    let doc1 = find();
    assert_eq!(Value::from("Document1Change"), get(&doc1, "name"));

    set(
        object(&first_reference(&doc1)),
        "name",
        "Document1ProxyChange",
    );

    flush_and_clear(&t);

    let doc1 = find();
    assert_eq!(Value::from("Document1ProxyChange"), get(&doc1, "name"));
}

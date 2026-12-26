//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1346Test.php

use std::sync::Once;

use php2rs_compatibility_tools::value::{Object, Value};
use php2rs_doctrine_mongodb_odm::mapping::attributes::Id;

use crate::array_collection::array_collection;
use crate::documents::{document, property, references, string};
use crate::require_server;
use crate::support::{TestCase, append, count, flush_and_clear, get, new_object, set};

const DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1346Document";
const REFERENCED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1346ReferencedDocument";

#[test]
fn testPublicProperty() {
    static ONCE: Once = Once::new();
    require_server!();
    ONCE.call_once(|| {
        document(
            DOCUMENT,
            vec![
                property("id", Id::default()),
                property("references", references(REFERENCED_DOCUMENT, "dbRef", &[])),
            ],
        );
        document(
            REFERENCED_DOCUMENT,
            vec![string("test"), property("id", Id::default())],
        );
    });
    let t = TestCase::new(
        "GH1346Test::testPublicProperty",
        &[DOCUMENT, REFERENCED_DOCUMENT],
    );
    let find = |class: &str, document: &Object| {
        let repository = t.dm.get_repository(class).unwrap();
        let found = repository.find(&get(document, "id")).unwrap();
        found.expect("a document")
    };
    let referenced1 = new_object(REFERENCED_DOCUMENT);
    let referenced2 = new_object(REFERENCED_DOCUMENT);
    let gh1346_document = new_object(DOCUMENT);
    set(&gh1346_document, "references", array_collection([]));
    append(
        &gh1346_document,
        "references",
        Value::Object(referenced1.clone()),
    );

    t.dm.persist(&referenced2).unwrap();
    t.dm.persist(&referenced1).unwrap();
    t.dm.persist(&gh1346_document).unwrap();
    flush_and_clear(&t);

    let gh1346_document = find(DOCUMENT, &gh1346_document);
    let referenced2 = find(REFERENCED_DOCUMENT, &referenced2);

    append(&gh1346_document, "references", Value::Object(referenced2));

    t.dm.persist(&gh1346_document).unwrap();
    t.dm.flush().unwrap();

    assert_eq!(2, count(&get(&gh1346_document, "references")));

    t.dm.flush().unwrap();
}

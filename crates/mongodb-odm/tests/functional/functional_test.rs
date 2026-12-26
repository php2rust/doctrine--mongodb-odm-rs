//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/FunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::documents::{AGENT, GUEST_SERVER, SERVER, test_case};
use crate::require_server;
use crate::support::{at, flush_and_clear, get, new_object, set};

#[test]
fn testPersistingNewDocumentWithOnlyOneReference() {
    require_server!();
    let t = test_case(
        "FunctionalTest::testPersistingNewDocumentWithOnlyOneReference",
        &[SERVER, GUEST_SERVER, AGENT],
    );
    let server = new_object(GUEST_SERVER);
    set(&server, "name", "test");
    t.dm.persist(&server).unwrap();
    t.dm.flush().unwrap();
    let id = get(&server, "id");

    t.dm.clear().unwrap();

    let server = t.dm.get_reference(GUEST_SERVER, &id).unwrap();

    let agent = new_object(AGENT);
    set(&agent, "server", Value::Object(server));
    t.dm.persist(&agent).unwrap();
    flush_and_clear(&t);

    let collection = t.dm.get_document_collection(AGENT).unwrap();
    let test = collection
        .find_one(&Value::Array(PhpArray::new()), &PhpArray::new())
        .unwrap();

    let server = at(&test, "server");
    assert_eq!(Value::from("servers"), at(&server, "$ref"));
    assert!(!at(&server, "$id").is_null());
    assert_eq!(
        Value::from("server_guest"),
        at(&server, "_doctrine_class_name")
    );
}

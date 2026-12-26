//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1990Test.php

use std::sync::Once;

use php2rs_compatibility_tools::value::Value;
use php2rs_doctrine_mongodb_odm::mapping::attributes::Id;

use crate::documents::{document, property, reference};
use crate::require_server;
use crate::support::{TestCase, flush_and_clear, get, new_object, set};

const DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1990Document";

#[test]
fn testInitialisationOfInverseProxy() {
    static ONCE: Once = Once::new();
    require_server!();
    ONCE.call_once(|| {
        document(
            DOCUMENT,
            vec![
                property("id", Id::default()),
                property("parent", reference(DOCUMENT, "dbRef", &[])),
            ],
        );
    });
    let t = TestCase::new("GH1990Test::testInitialisationOfInverseProxy", &[DOCUMENT]);
    // Generate proxy class using generateProxyClasses to ensure it is
    // consistent with other proxy classes
    let metadata = t.dm.get_class_metadata(DOCUMENT).unwrap();
    t.dm.get_proxy_factory().generate_proxy_classes(&[metadata]);

    let parent = new_object(DOCUMENT);
    let child = new_object(DOCUMENT);
    set(&child, "parent", Value::Object(parent.clone()));
    t.dm.persist(&parent).unwrap();
    t.dm.persist(&child).unwrap();

    flush_and_clear(&t);

    t.dm.find(DOCUMENT, &get(&child, "id")).unwrap();

    assert_eq!(DOCUMENT, child.class());
}

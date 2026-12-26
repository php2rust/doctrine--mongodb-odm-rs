//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM91Test.php

use crate::php::*;

const MODM91_EVENT_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM91EventListener";
const EVENTS_PREUPDATE: &str = "preUpdate";
const EVENTS_POSTUPDATE: &str = "postUpdate";
const MODM91_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM91TestDocument";
const MODM91_TEST_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM91TestEmbeddedDocument";

/// The classes of the file.
pub fn declare() {
    class(MODM91_EVENT_LISTENER)
        .property(property("called").default(array![]))
        .method("__call", |this, a| {
            let method = param(a, 0);
            let args_value = param(a, 1);
            let document = args_value.at(0)?.call("getDocument", &[])?;
            let class_name = get_class(args![document])?;
            this.clone().write(
                &[property_step("called"), at(&method), Step::Push],
                &class_name,
            )?;
            Ok(Value::Null)
        })
        .declare();
    class(MODM91_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("embedded").attribute(
            "EmbedOne",
            named! { targetDocument: MODM91_TEST_EMBEDDED_DOCUMENT },
        ))
        .declare();
    class(MODM91_TEST_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM91Test",
    ..TestClass::BASE
};

fn getDocumentManager(this: &Case, _: &[Value]) -> R {
    this.set("listener", new(MODM91_EVENT_LISTENER, &[])?)?;
    let evm = this.dm().call("getEventManager", &[])?;
    let events = array![EVENTS_PREUPDATE, EVENTS_POSTUPDATE];
    evm.call("addEventListener", args![events, this.get("listener")?])?;

    Ok(this.dm())
}

#[test]
fn testDocumentWithEmbeddedDocumentNotUpdated() {
    run(
        &TEST,
        "testDocumentWithEmbeddedDocumentNotUpdated",
        |this| {
            let dm = getDocumentManager(this, &[])?;

            let mut test_doc = new(MODM91_TEST_DOCUMENT, &[])?;
            test_doc.set("name", "test doc")?;
            test_doc.set("embedded", new(MODM91_TEST_EMBEDDED_DOCUMENT, &[])?)?;

            dm.call("persist", args![test_doc])?;
            dm.call("flush", &[])?;
            dm.call("clear", &[])?;

            test_doc = dm.call("find", args![MODM91_TEST_DOCUMENT, test_doc.get("id")?])?;
            dm.call("flush", &[])?;
            dm.call("clear", &[])?;

            let called = array![];
            assert_equals(&called, this.get("listener")?.get("called")?);
            Ok(())
        },
    );
}

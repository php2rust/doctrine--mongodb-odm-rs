//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM83Test.php

use crate::php::*;

const MODM83_EVENT_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM83EventListener";
const EVENTS_PREUPDATE: &str = "preUpdate";
const EVENTS_POSTUPDATE: &str = "postUpdate";
const MODM83_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM83TestDocument";
const MODM83_TEST_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM83TestEmbeddedDocument";
const MODM83_OTHER_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM83OtherDocument";

/// The classes of the file.
pub fn declare() {
    class(MODM83_EVENT_LISTENER)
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
    class(MODM83_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("embedded").attribute(
            "EmbedOne",
            named! { targetDocument: MODM83_TEST_EMBEDDED_DOCUMENT },
        ))
        .declare();
    class(MODM83_TEST_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(MODM83_OTHER_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM83Test",
    ..TestClass::BASE
};

fn getDocumentManager(this: &Case, _: &[Value]) -> R {
    this.set("listener", new(MODM83_EVENT_LISTENER, &[])?)?;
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

            let mut won = new(MODM83_TEST_DOCUMENT, &[])?;
            won.set("name", "Parent")?;
            won.set("embedded", new(MODM83_TEST_EMBEDDED_DOCUMENT, &[])?)?;
            won.get("embedded")?.set("name", "Child")?;
            let mut too = new(MODM83_OTHER_DOCUMENT, &[])?;
            too.set("name", "Neighbor")?;
            dm.call("persist", args![won])?;
            dm.call("persist", args![too])?;
            dm.call("flush", &[])?;
            dm.call("clear", &[])?;

            won = dm.call("find", args![MODM83_TEST_DOCUMENT, won.get("id")?])?;
            too = dm.call("find", args![MODM83_OTHER_DOCUMENT, too.get("id")?])?;
            too.set("name", "Bob")?;
            dm.call("flush", &[])?;
            dm.call("clear", &[])?;

            let called = array! { EVENTS_PREUPDATE => array![MODM83_OTHER_DOCUMENT], EVENTS_POSTUPDATE => array![MODM83_OTHER_DOCUMENT] };
            assert_equals(&called, this.get("listener")?.get("called")?);
            Ok(())
        },
    );
}

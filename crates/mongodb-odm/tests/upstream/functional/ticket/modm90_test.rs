//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM90Test.php

use crate::php::*;

const MODM90_EVENT_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM90EventListener";
const EVENTS_PREUPDATE: &str = "preUpdate";
const EVENTS_POSTUPDATE: &str = "postUpdate";
const MODM90_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM90TestDocument";
const MODM90_TEST_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM90TestEmbeddedDocument";
const MODM90_TEST2_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM90Test2EmbeddedDocument";

/// The classes of the file.
pub fn declare() {
    class(MODM90_EVENT_LISTENER)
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
    class(MODM90_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("embedded")
            .attribute("EmbedOne", named! { discriminatorField: "type", discriminatorMap: array! { "test" => MODM90_TEST_EMBEDDED_DOCUMENT, "test2" => MODM90_TEST2_EMBEDDED_DOCUMENT } }))
        .declare();
    class(MODM90_TEST_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(MODM90_TEST2_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("type").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM90Test",
    ..TestClass::BASE
};

fn getDocumentManager(this: &Case, _: &[Value]) -> R {
    this.set("listener", new(MODM90_EVENT_LISTENER, &[])?)?;
    let evm = this.dm().call("getEventManager", &[])?;
    let events = array![EVENTS_PREUPDATE, EVENTS_POSTUPDATE];
    evm.call("addEventListener", args![events, this.get("listener")?])?;

    Ok(this.dm())
}

#[test]
fn testDocumentWithEmbeddedDocumentNotUpdatedOnFlush() {
    run(
        &TEST,
        "testDocumentWithEmbeddedDocumentNotUpdatedOnFlush",
        |this| {
            let dm = getDocumentManager(this, &[])?;

            let mut test_doc = new(MODM90_TEST_DOCUMENT, &[])?;
            test_doc.set("name", "Parent")?;
            test_doc.set("embedded", new(MODM90_TEST_EMBEDDED_DOCUMENT, &[])?)?;
            test_doc.get("embedded")?.set("name", "Child")?;
            dm.call("persist", args![test_doc])?;
            dm.call("flush", &[])?;
            dm.call("clear", &[])?;

            test_doc = dm.call("find", args![MODM90_TEST_DOCUMENT, test_doc.get("id")?])?;

            // run a flush, in theory, nothing should be flushed.
            dm.call("flush", &[])?;
            dm.call("clear", &[])?;

            // no update events should be called
            let called = array![];
            assert_equals(&called, this.get("listener")?.get("called")?);
            Ok(())
        },
    );
}

// Ensures that the descriminator field is not unset if it's a
// real property on the document.
#[test]
fn testDiscriminatorFieldValuePresentIfRealProperty() {
    run(
        &TEST,
        "testDiscriminatorFieldValuePresentIfRealProperty",
        |this| {
            let dm = getDocumentManager(this, &[])?;

            let mut test_doc = new(MODM90_TEST_DOCUMENT, &[])?;
            test_doc.set("name", "Parent")?;
            test_doc.set("embedded", new(MODM90_TEST2_EMBEDDED_DOCUMENT, &[])?)?;
            test_doc.get("embedded")?.set("name", "Child")?;
            dm.call("persist", args![test_doc])?;
            dm.call("flush", &[])?;
            dm.call("clear", &[])?;

            test_doc = dm.call("find", args![MODM90_TEST_DOCUMENT, test_doc.get("id")?])?;

            assert_instance_of(MODM90_TEST2_EMBEDDED_DOCUMENT, test_doc.get("embedded")?);
            assert_equals("test2", test_doc.get("embedded")?.get("type")?);
            Ok(())
        },
    );
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM67Test.php

use crate::php::*;

const MODM67_TEST_EVENT_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM67TestEventListener";
const EVENTS_PREPERSIST: &str = "prePersist";
const EVENTS_POSTPERSIST: &str = "postPersist";
const EVENTS_PREUPDATE: &str = "preUpdate";
const EVENTS_POSTUPDATE: &str = "postUpdate";
const MODM67_DERIVED_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM67DerivedClass";
const MODM67_EMBEDDED_OBJECT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM67EmbeddedObject";

/// The classes of the file.
pub fn declare() {
    class(MODM67_TEST_EVENT_LISTENER)
        .property(property("documentManager"))
        .method("__construct", |this, a| {
            let document_manager = param(a, 0);
            this.set("documentManager", &document_manager)?;
            Ok(Value::Null)
        })
        .method("prePersist", |_, a| {
            let event_args = param(a, 0);
            let document = event_args.call("getDocument", &[])?;
            if !document.is(MODM67_EMBEDDED_OBJECT) {
                return Ok(Value::Null);
            }

            document.set("prePersist", true)?;
            Ok(Value::Null)
        })
        .method("postPersist", |_, a| {
            let event_args = param(a, 0);
            let document = event_args.call("getDocument", &[])?;
            if !document.is(MODM67_EMBEDDED_OBJECT) {
                return Ok(Value::Null);
            }

            document.set("postPersist", true)?;
            Ok(Value::Null)
        })
        .method("preUpdate", |_, a| {
            let event_args = param(a, 0);
            let document = event_args.call("getDocument", &[])?;
            if !document.is(MODM67_EMBEDDED_OBJECT) {
                return Ok(Value::Null);
            }

            document.set("preUpdate", true)?;
            Ok(Value::Null)
        })
        .method("postUpdate", |_, a| {
            let event_args = param(a, 0);
            let document = event_args.call("getDocument", &[])?;
            if !document.is(MODM67_EMBEDDED_OBJECT) {
                return Ok(Value::Null);
            }

            document.set("postUpdate", true)?;
            Ok(Value::Null)
        })
        .declare();
    class(MODM67_DERIVED_CLASS)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embedOne").attribute(
            "EmbedOne",
            named! { targetDocument: MODM67_EMBEDDED_OBJECT },
        ))
        .declare();
    class(MODM67_EMBEDDED_OBJECT)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("numAccesses")
                .default(0)
                .attribute("Field", named! { r#type: "int" }),
        )
        .property(
            property("prePersist")
                .default(false)
                .attribute("Field", named! { r#type: "bool" }),
        )
        .property(
            property("postPersist")
                .default(false)
                .attribute("Field", named! { r#type: "bool" }),
        )
        .property(
            property("preUpdate")
                .default(false)
                .attribute("Field", named! { r#type: "bool" }),
        )
        .property(
            property("postUpdate")
                .default(false)
                .attribute("Field", named! { r#type: "bool" }),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM67Test",
    ..TestClass::BASE
};

fn getDocumentManager(this: &Case, _: &[Value]) -> R {
    this.set(
        "listener",
        new(MODM67_TEST_EVENT_LISTENER, args![this.dm()])?,
    )?;
    let evm = this.dm().call("getEventManager", &[])?;
    let events = array![
        EVENTS_PREPERSIST,
        EVENTS_POSTPERSIST,
        EVENTS_PREUPDATE,
        EVENTS_POSTUPDATE
    ];
    evm.call("addEventListener", args![events, this.get("listener")?])?;

    Ok(this.dm())
}

#[test]
fn testDerivedClassListener() {
    run(&TEST, "testDerivedClassListener", |this| {
        let dm = getDocumentManager(this, &[])?;

        let mut test_doc = new(MODM67_DERIVED_CLASS, &[])?;
        test_doc.set("embedOne", new(MODM67_EMBEDDED_OBJECT, &[])?)?;

        dm.call("persist", args![test_doc])?;
        dm.call("flush", &[])?;

        assert_true(test_doc.get("embedOne")?.get("prePersist")?);
        assert_true(test_doc.get("embedOne")?.get("postPersist")?);

        assert_false(test_doc.get("embedOne")?.get("preUpdate")?);
        assert_false(test_doc.get("embedOne")?.get("postUpdate")?);

        dm.call("clear", &[])?;

        test_doc = dm.call("find", args![MODM67_DERIVED_CLASS, test_doc.get("id")?])?;
        test_doc.get("embedOne")?.set("numAccesses", 1)?;
        dm.call("flush", &[])?;

        assert_true(test_doc.get("embedOne")?.get("preUpdate")?);
        assert_true(test_doc.get("embedOne")?.get("postUpdate")?);
        Ok(())
    });
}

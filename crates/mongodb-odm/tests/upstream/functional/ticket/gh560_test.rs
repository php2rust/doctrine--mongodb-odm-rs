//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH560Test.php

use crate::php::*;

const GH560_EVENT_SUBSCRIBER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH560EventSubscriber";
const EVENTS_PREPERSIST: &str = "prePersist";
const EVENTS_POSTPERSIST: &str = "postPersist";
const GH560_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH560Document";
const EVENTS_PREUPDATE: &str = "preUpdate";
const EVENTS_POSTUPDATE: &str = "postUpdate";
const EVENT_SUBSCRIBER: &str = "Doctrine\\Common\\EventSubscriber";

/// The classes of the file.
pub fn declare() {
    class(GH560_EVENT_SUBSCRIBER)
        .implements(EVENT_SUBSCRIBER)
        .property(property("called").default(array![]))
        .property(property("events"))
        .method("__construct", |this, a| {
            let events = param(a, 0);
            this.set("events", &events)?;
            Ok(Value::Null)
        })
        .method("getSubscribedEvents", |this, _| this.get("events"))
        .method("__call", |this, a| {
            let event_name = param(a, 0);
            let args_value = param(a, 1);
            this.clone().write(
                &[property_step("called"), Step::Push],
                array![
                    event_name,
                    get_class(args![args_value.at(0)?.call("getDocument", &[])?])?
                ],
            )?;
            Ok(Value::Null)
        })
        .declare();
    class(GH560_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "NONE" }))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let id = param(a, 0);
            let name = param(a, 1);
            this.set("id", &id)?;
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH560Test",
    ..TestClass::BASE
};

#[test]
fn testPersistListenersAreCalled() {
    run_with(
        &TEST,
        "testPersistListenersAreCalled",
        &[provideDocumentIds],
        |this, a| {
            let id = param(a, 0);
            let listener = new(
                GH560_EVENT_SUBSCRIBER,
                args![array![EVENTS_PREPERSIST, EVENTS_POSTPERSIST]],
            )?;

            this.dm()
                .call("getEventManager", &[])?
                .call("addEventSubscriber", args![listener])?;

            let doc = new(GH560_DOCUMENT, args![id, "test"])?;
            this.dm().call("persist", args![doc])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let called = array![
                array![EVENTS_PREPERSIST, GH560_DOCUMENT],
                array![EVENTS_POSTPERSIST, GH560_DOCUMENT]
            ];

            assert_equals(&called, listener.get("called")?);
            Ok(())
        },
    );
}

#[test]
fn testDocumentWithCustomIdStrategyIsSavedAndFoundFromDatabase() {
    run_with(
        &TEST,
        "testDocumentWithCustomIdStrategyIsSavedAndFoundFromDatabase",
        &[provideDocumentIds],
        |this, a| {
            let id = param(a, 0);
            let mut doc = new(GH560_DOCUMENT, args![id, "test"])?;
            this.dm().call("persist", args![doc])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            doc = this.dm().call("find", args![GH560_DOCUMENT, id])?;
            assert_equals(&id, doc.get("id")?);
            Ok(())
        },
    );
}

#[test]
fn testUpdateListenersAreCalled() {
    run_with(
        &TEST,
        "testUpdateListenersAreCalled",
        &[provideDocumentIds],
        |this, a| {
            let id = param(a, 0);
            let listener = new(
                GH560_EVENT_SUBSCRIBER,
                args![array![EVENTS_PREUPDATE, EVENTS_POSTUPDATE]],
            )?;

            this.dm()
                .call("getEventManager", &[])?
                .call("addEventSubscriber", args![listener])?;

            let doc = new(GH560_DOCUMENT, args![id, "test"])?;
            this.dm().call("persist", args![doc])?;
            this.dm().call("flush", &[])?;

            doc.set("name", "changed")?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let called = array![
                array![EVENTS_PREUPDATE, GH560_DOCUMENT],
                array![EVENTS_POSTUPDATE, GH560_DOCUMENT]
            ];

            assert_equals(&called, listener.get("called")?);
            Ok(())
        },
    );
}

fn provideDocumentIds(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![123_456],
        array!["516ee7636803faea5600090a:path10421"]
    ])
}

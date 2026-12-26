//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1138Test.php

use crate::php::{test_case as base, *};

const COMMAND_LOGGER: &str = "Doctrine\\ODM\\MongoDB\\APM\\CommandLogger";
const GH1138_LISTENER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1138Listener";
const EVENTS_ONFLUSH: &str = "onFlush";
const GH1138_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1138Document";

/// The classes of the file.
pub fn declare() {
    class(GH1138_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH1138_LISTENER)
        .property(property("inserts").default(0))
        .property(property("updates").default(0))
        .method("onFlush", |this, a| {
            let args_value = param(a, 0);
            let dm = args_value.call("getDocumentManager", &[])?;
            let uow = dm.call("getUnitOfWork", &[])?;

            for (_, document) in uow.call("getScheduledDocumentInsertions", &[])?.each()? {
                this.set("inserts", ops::add(&this.get("inserts")?, &Value::Int(1))?)?;
                if !document.is(GH1138_DOCUMENT) {
                    continue;
                }

                document.set("name", concat(args![document.get("name")?, "-changed"]))?;
                let cm = dm.call("getClassMetadata", args![GH1138_DOCUMENT])?;
                uow.call("recomputeSingleDocumentChangeSet", args![cm, document])?;
            }

            for (_, document) in uow.call("getScheduledDocumentUpdates", &[])?.each()? {
                this.set("updates", ops::add(&this.get("updates")?, &Value::Int(1))?)?;
            }
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1138Test",
    set_up: setUp,
    tear_down: tearDown,
    allows_transactions: false,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("logger", new(COMMAND_LOGGER, &[])?)?;
    this.get("logger")?.call("register", &[])?;
    Ok(Value::Null)
}

fn tearDown(this: &Case, _: &[Value]) -> R {
    this.get("logger")?.call("unregister", &[])?;

    base::tearDown(this, &[])?;
    Ok(Value::Null)
}

#[test]
fn testUpdatingDocumentBeforeItsInsertionShouldNotEntailMultipleQueries() {
    run(
        &TEST,
        "testUpdatingDocumentBeforeItsInsertionShouldNotEntailMultipleQueries",
        |this| {
            let listener = new(GH1138_LISTENER, &[])?;
            this.dm()
                .call("getEventManager", &[])?
                .call("addEventListener", args![EVENTS_ONFLUSH, listener])?;

            let doc = new(GH1138_DOCUMENT, &[])?;
            doc.set("name", "foo")?;

            this.dm().call("persist", args![doc])?;
            this.dm().call("flush", &[])?;

            assert_count(1, this.get("logger")?);
            assert_equals("foo-changed", doc.get("name")?);
            assert_equals(1, listener.get("inserts")?);
            assert_equals(0, listener.get("updates")?);
            Ok(())
        },
    );
}

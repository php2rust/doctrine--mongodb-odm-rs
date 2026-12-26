//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM167Test.php

use crate::php::{test_case as base, *};

const MODM167_EVENT_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM167EventListener";
const EVENTS_ONFLUSH: &str = "onFlush";
const USER: &str = "Documents\\User";

/// The classes of the file.
pub fn declare() {
    class(MODM167_EVENT_LISTENER)
        .method("onFlush", |_, a| {
            let event_args = param(a, 0);
            let document_manager = event_args.call("getDocumentManager", &[])?;
            let unit_of_work = document_manager.call("getUnitOfWork", &[])?;

            for (_, document) in unit_of_work
                .call("getScheduledDocumentInsertions", &[])?
                .each()?
            {
                unit_of_work.call("detach", args![document])?;
            }
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM167Test",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("listener", new(MODM167_EVENT_LISTENER, &[])?)?;
    let evm = this.dm().call("getEventManager", &[])?;
    evm.call(
        "addEventListener",
        args![EVENTS_ONFLUSH, this.get("listener")?],
    )?;
    Ok(Value::Null)
}

#[test]
fn testDetatchNewDocumentDuringOnFlush() {
    run(&TEST, "testDetatchNewDocumentDuringOnFlush", |this| {
        // create a test document
        let mut test = new(USER, &[])?;
        test.call("setUsername", args!["toby"])?;

        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let repository = this
            .dm()
            .call("getRepository", args![get_class(args![test])?])?;
        test = repository.call("find", args![test.call("getId", &[])?])?;

        assert_null(&test);
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM166Test.php

use crate::php::{test_case as base, *};

const MODM166_EVENT_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM166EventListener";
const EVENTS_ONFLUSH: &str = "onFlush";
const USER: &str = "Documents\\User";
const PHONENUMBER: &str = "Documents\\Phonenumber";

/// The classes of the file.
pub fn declare() {
    class(MODM166_EVENT_LISTENER)
        .method("onFlush", |_, a| {
            let event_args = param(a, 0);
            let document_manager = event_args.call("getDocumentManager", &[])?;
            let unit_of_work = document_manager.call("getUnitOfWork", &[])?;

            for (_, document) in unit_of_work
                .call("getScheduledDocumentUpdates", &[])?
                .each()?
            {
                let metadata = document_manager
                    .call("getClassMetadata", args![get_class(args![document])?])?;
                document.call("addPhonenumber", args![new(PHONENUMBER, args!["2222"])?])?;
                unit_of_work.call(
                    "recomputeSingleDocumentChangeSet",
                    args![metadata, document],
                )?;
            }
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM166Test",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("listener", new(MODM166_EVENT_LISTENER, &[])?)?;
    let evm = this.dm().call("getEventManager", &[])?;
    evm.call(
        "addEventListener",
        args![EVENTS_ONFLUSH, this.get("listener")?],
    )?;
    Ok(Value::Null)
}

#[test]
fn testUpdateCollectionDuringOnFlushAndRecomputSingleDocumentChangeSet() {
    run(
        &TEST,
        "testUpdateCollectionDuringOnFlushAndRecomputSingleDocumentChangeSet",
        |this| {
            // create a test document
            let mut test = new(USER, &[])?;
            test.call("setUsername", args!["toby"])?;
            test.call("addPhonenumber", args![new(PHONENUMBER, args!["1111"])?])?;

            this.dm().call("persist", args![test])?;
            this.dm().call("flush", &[])?;

            test.call("setUsername", args!["lucy"])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let repository = this
                .dm()
                .call("getRepository", args![get_class(args![test])?])?;
            test = repository.call("findOneBy", args![array! { "username" => "lucy" }])?;

            let mut phonenumbers = array![];
            for (_, phonenumber) in test.call("getPhonenumbers", &[])?.each()? {
                phonenumbers.write(&[Step::Push], phonenumber.call("getPhonenumber", &[])?)?;
            }

            sort(&mut phonenumbers)?;

            assert_equals(array!["1111", "2222"], &phonenumbers);
            Ok(())
        },
    );
}

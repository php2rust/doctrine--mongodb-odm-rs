//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1058Test.php

use crate::php::*;

const EVENTS_ONFLUSH: &str = "onFlush";
const GH1058_LISTENER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1058Listener";
const GH1058_PERSIST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1058PersistDocument";
const GH1058_UPSERT_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1058UpsertDocument";
const EXCEPTION: &str = "Exception";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

/// The classes of the file.
pub fn declare() {
    class(GH1058_LISTENER)
        .method("onFlush", |_, a| {
            let args_value = param(a, 0);
            let dm = args_value.call("getDocumentManager", &[])?;
            let uow = dm.call("getUnitOfWork", &[])?;

            for (_, document) in array_merge(args![
                uow.call("getScheduledDocumentInsertions", &[])?,
                uow.call("getScheduledDocumentUpserts", &[])?
            ])?
            .each()?
            {
                document.call("setValue", args!["value 2"])?;
                let metadata = dm.call("getClassMetadata", args![get_class(args![document])?])?;
                dm.call("getUnitOfWork", &[])?.call(
                    "recomputeSingleDocumentChangeSet",
                    args![metadata, document],
                )?;

                if uow
                    .call("isScheduledForUpdate", args![document])?
                    .is_truthy()
                {
                    return throw(new(
                        EXCEPTION,
                        args!["Document should not be scheduled for update!"],
                    )?);
                }
            }
            Ok(Value::Null)
        })
        .declare();
    class(GH1058_PERSIST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("value")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("setValue", |this, a| {
            let value = param(a, 0);
            this.set("value", &value)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH1058_UPSERT_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("value")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("generateId", |this, _| {
            if isset(|| Ok(this.get("id")?)) {
                return Ok(Value::Null);
            }

            this.set("id", text(&new(OBJECT_ID, &[])?))?;
            Ok(Value::Null)
        })
        .method("setValue", |this, a| {
            let value = param(a, 0);
            this.set("value", &value)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1058Test",
    ..TestClass::BASE
};

#[test]
fn testModifyingDuringOnFlushEventNewDocument() {
    run(
        &TEST,
        "testModifyingDuringOnFlushEventNewDocument",
        |this| {
            this.dm().call("getEventManager", &[])?.call(
                "addEventListener",
                args![array![EVENTS_ONFLUSH], new(GH1058_LISTENER, &[])?],
            )?;
            let document = new(GH1058_PERSIST_DOCUMENT, &[])?;
            document.call("setValue", args!["value 1"])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

#[test]
fn testModifyingDuringOnFlushEventNewDocumentWithId() {
    run(
        &TEST,
        "testModifyingDuringOnFlushEventNewDocumentWithId",
        |this| {
            this.dm().call("getEventManager", &[])?.call(
                "addEventListener",
                args![array![EVENTS_ONFLUSH], new(GH1058_LISTENER, &[])?],
            )?;
            let document = new(GH1058_UPSERT_DOCUMENT, &[])?;
            document.call("generateId", &[])?;
            document.call("setValue", args!["value 1"])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;
            Ok(())
        },
    );
}

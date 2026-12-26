//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH999Test.php

use crate::php::*;

const EVENTS_ONFLUSH: &str = "onFlush";
const GH999_LISTENER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH999Listener";
const GH999_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH999Document";
const EXCEPTION: &str = "Exception";

/// The classes of the file.
pub fn declare() {
    class(GH999_LISTENER)
        .method("onFlush", |_, a| {
            let args_value = param(a, 0);
            let dm = args_value.call("getDocumentManager", &[])?;

            for (_, document) in dm
                .call("getUnitOfWork", &[])?
                .call("getScheduledDocumentInsertions", &[])?
                .each()?
            {
                document.call("setName", args!["name #changed"])?;
                let metadata = dm.call("getClassMetadata", args![get_class(args![document])?])?;
                dm.call("getUnitOfWork", &[])?.call(
                    "recomputeSingleDocumentChangeSet",
                    args![metadata, document],
                )?;
            }
            Ok(Value::Null)
        })
        .declare();
    class(GH999_DOCUMENT)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("postUpdate", |_, _| {
            return throw(new(
                EXCEPTION,
                args!["Did not expect postUpdate to be called when persisting a new document"],
            )?);
        })
        .method_attribute("postUpdate", "PostUpdate", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH999Test",
    ..TestClass::BASE
};

#[test]
fn testModifyingInFlushHandler() {
    run(&TEST, "testModifyingInFlushHandler", |this| {
        this.dm().call("getEventManager", &[])?.call(
            "addEventListener",
            args![array![EVENTS_ONFLUSH], new(GH999_LISTENER, &[])?],
        )?;

        let mut document = new(GH999_DOCUMENT, args!["name"])?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("find", args![GH999_DOCUMENT, document.call("getId", &[])?])?;
        assert_same("name #changed", document.call("getName", &[])?);
        Ok(())
    });
}

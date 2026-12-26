//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH936Test.php

use crate::php::{test_case as base, *};

const GH936_LISTENER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH936Listener";
const EVENTS_POSTREMOVE: &str = "postRemove";
const GH936_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH936Document";

/// The classes of the file.
pub fn declare() {
    class(GH936_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("ref").attribute(
            "ReferenceOne",
            named! { targetDocument: GH936_DOCUMENT, cascade: array!["persist", "remove"] },
        ))
        .method("__construct", |this, a| {
            let ref_value = param(a, 0);
            this.set("ref", &ref_value)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH936_LISTENER)
        .property(typed_property("removed", "array").default(array![]))
        .method("postRemove", |this, a| {
            let args_value = param(a, 0);
            this.clone().write(
                &[property_step("removed"), Step::Push],
                args_value.call("getDocument", &[])?,
            )?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH936Test",
    ..TestClass::BASE
};

#[test]
fn testRemoveCascadesThroughProxyDocuments() {
    run(&TEST, "testRemoveCascadesThroughProxyDocuments", |this| {
        let listener = new(GH936_LISTENER, &[])?;
        this.dm()
            .call("getEventManager", &[])?
            .call("addEventListener", args![EVENTS_POSTREMOVE, listener])?;

        let baz = new(GH936_DOCUMENT, &[])?;
        let bar = new(GH936_DOCUMENT, args![baz])?;
        let mut foo = new(GH936_DOCUMENT, args![bar])?;

        this.dm().call("persist", args![foo])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        foo = this
            .dm()
            .call("find", args![GH936_DOCUMENT, foo.get("id")?])?;

        assert_true(base::isLazyObject(this, args![foo.get("ref")?])?);

        this.dm().call("remove", args![foo])?;
        this.dm().call("flush", &[])?;

        assert_count(3, listener.get("removed")?);
        assert_null(
            this.dm()
                .call("find", args![GH936_DOCUMENT, foo.get("id")?])?,
        );
        assert_null(
            this.dm()
                .call("find", args![GH936_DOCUMENT, bar.get("id")?])?,
        );
        assert_null(
            this.dm()
                .call("find", args![GH936_DOCUMENT, baz.get("id")?])?,
        );
        Ok(())
    });
}

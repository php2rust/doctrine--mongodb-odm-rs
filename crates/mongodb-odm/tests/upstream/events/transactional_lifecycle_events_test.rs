//! Upstream: doctrine/mongodb-odm tests/Tests/Events/TransactionalLifecycleEventsTest.php

use crate::php::{test_case as base, *};

const ROOT_EVENT_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\RootEventDocument";
const EMBEDDED_EVENT_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Events\\EmbeddedEventDocument";
const CLIENT: &str = "MongoDB\\Client";
const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";
const BASE_EVENT_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\BaseEventDocument";
const TYPE_STRING: &str = "string";
const SESSION: &str = "MongoDB\\Driver\\Session";

/// The classes of the file.
pub fn declare() {
    class(BASE_EVENT_DOCUMENT)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(
            typed_property("name", "?string")
                .default(Value::Null)
                .attribute("Field", named! { r#type: TYPE_STRING }),
        )
        .property(typed_property("preUpdate", "int").default(0))
        .property(typed_property("postPersist", "int").default(0))
        .property(typed_property("postUpdate", "int").default(0))
        .property(typed_property("postRemove", "int").default(0))
        .method("__construct", |_, _| Ok(Value::Null))
        // @ODM\PreUpdate
        .method("preUpdate", |this, a| {
            let e = param(a, 0);
            this.call("assertTransactionState", args![e])?;
            this.set(
                "preUpdate",
                ops::add(&this.get("preUpdate")?, &Value::Int(1))?,
            )?;
            Ok(Value::Null)
        })
        .method_attribute("preUpdate", "PreUpdate", named! {})
        .method("postPersist", |this, a| {
            let e = param(a, 0);
            this.call("assertTransactionState", args![e])?;
            this.set(
                "postPersist",
                ops::add(&this.get("postPersist")?, &Value::Int(1))?,
            )?;
            Ok(Value::Null)
        })
        .method_attribute("postPersist", "PostPersist", named! {})
        .method("postUpdate", |this, a| {
            let e = param(a, 0);
            this.call("assertTransactionState", args![e])?;
            this.set(
                "postUpdate",
                ops::add(&this.get("postUpdate")?, &Value::Int(1))?,
            )?;
            Ok(Value::Null)
        })
        .method_attribute("postUpdate", "PostUpdate", named! {})
        .method("postRemove", |this, a| {
            let e = param(a, 0);
            this.call("assertTransactionState", args![e])?;
            this.set(
                "postRemove",
                ops::add(&this.get("postRemove")?, &Value::Int(1))?,
            )?;
            Ok(Value::Null)
        })
        .method_attribute("postRemove", "PostRemove", named! {})
        .method("assertTransactionState", |_, a| {
            let e = param(a, 0);
            assert_true(e.call("isInTransaction", &[])?);
            assert_instance_of(SESSION, e.get("session")?);
            Ok(Value::Null)
        })
        .declare();
    class(EMBEDDED_EVENT_DOCUMENT)
        .extends(BASE_EVENT_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .declare();
    class(ROOT_EVENT_DOCUMENT)
        .extends(BASE_EVENT_DOCUMENT)
        .attribute("Document", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property(
                "embedded",
                "?Doctrine\\ODM\\MongoDB\\Tests\\Events\\EmbeddedEventDocument",
            )
            .attribute(
                "EmbedOne",
                named! { targetDocument: EMBEDDED_EVENT_DOCUMENT },
            ),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Events\\TransactionalLifecycleEventsTest",
    set_up: setUp,
    document_manager: createTestDocumentManager,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    base::skipTestIfTransactionalFlushDisabled(this, &[])?;
    Ok(Value::Null)
}

#[test]
fn testPersistEvents() {
    run(&TEST, "testPersistEvents", |this| {
        let root = new(ROOT_EVENT_DOCUMENT, &[])?;
        root.set("name", "root")?;

        root.set("embedded", new(EMBEDDED_EVENT_DOCUMENT, &[])?)?;
        root.get("embedded")?.set("name", "embedded")?;

        base::createFailPoint(this, args!["insert", true])?;

        this.dm().call("persist", args![root])?;
        this.dm().call("flush", &[])?;

        assert_same(1, root.get("postPersist")?);
        assert_same(1, root.get("embedded")?.get("postPersist")?);
        Ok(())
    });
}

#[test]
fn testUpdateEvents() {
    run(&TEST, "testUpdateEvents", |this| {
        let root = new(ROOT_EVENT_DOCUMENT, &[])?;
        root.set("name", "root")?;

        root.set("embedded", new(EMBEDDED_EVENT_DOCUMENT, &[])?)?;
        root.get("embedded")?.set("name", "embedded")?;

        this.dm().call("persist", args![root])?;
        this.dm().call("flush", &[])?;

        base::createFailPoint(this, args!["update", true])?;

        root.set("name", "updated")?;
        root.get("embedded")?.set("name", "updated")?;

        this.dm().call("flush", &[])?;

        assert_same(1, root.get("preUpdate")?);
        assert_same(1, root.get("postUpdate")?);
        assert_same(1, root.get("embedded")?.get("preUpdate")?);
        assert_same(1, root.get("embedded")?.get("postUpdate")?);
        Ok(())
    });
}

#[test]
fn testUpdateEventsRootOnly() {
    run(&TEST, "testUpdateEventsRootOnly", |this| {
        let root = new(ROOT_EVENT_DOCUMENT, &[])?;
        root.set("name", "root")?;

        root.set("embedded", new(EMBEDDED_EVENT_DOCUMENT, &[])?)?;
        root.get("embedded")?.set("name", "embedded")?;

        this.dm().call("persist", args![root])?;
        this.dm().call("flush", &[])?;

        base::createFailPoint(this, args!["update", true])?;

        root.set("name", "updated")?;

        this.dm().call("flush", &[])?;

        assert_same(1, root.get("preUpdate")?);
        assert_same(1, root.get("postUpdate")?);
        assert_same(0, root.get("embedded")?.get("preUpdate")?);
        assert_same(0, root.get("embedded")?.get("postUpdate")?);
        Ok(())
    });
}

#[test]
fn testUpdateEventsEmbeddedOnly() {
    run(&TEST, "testUpdateEventsEmbeddedOnly", |this| {
        let root = new(ROOT_EVENT_DOCUMENT, &[])?;
        root.set("name", "root")?;

        root.set("embedded", new(EMBEDDED_EVENT_DOCUMENT, &[])?)?;
        root.get("embedded")?.set("name", "embedded")?;

        this.dm().call("persist", args![root])?;
        this.dm().call("flush", &[])?;

        base::createFailPoint(this, args!["update", true])?;

        root.get("embedded")?.set("name", "updated")?;

        this.dm().call("flush", &[])?;

        assert_same(1, root.get("preUpdate")?);
        assert_same(1, root.get("postUpdate")?);

        assert_same(1, root.get("embedded")?.get("preUpdate")?);
        assert_same(1, root.get("embedded")?.get("postUpdate")?);
        Ok(())
    });
}

#[test]
fn testUpdateEventsWithNewEmbeddedDocument() {
    run(&TEST, "testUpdateEventsWithNewEmbeddedDocument", |this| {
        let first_embedded = new(EMBEDDED_EVENT_DOCUMENT, &[])?;
        first_embedded.set("name", "embedded")?;

        let second_embedded = new(EMBEDDED_EVENT_DOCUMENT, &[])?;
        second_embedded.set("name", "new")?;

        let root = new(ROOT_EVENT_DOCUMENT, &[])?;
        root.set("name", "root")?;
        root.set("embedded", &first_embedded)?;

        this.dm().call("persist", args![root])?;
        this.dm().call("flush", &[])?;

        base::createFailPoint(this, args!["update", true])?;

        root.set("name", "updated")?;
        root.set("embedded", &second_embedded)?;

        this.dm().call("flush", &[])?;

        assert_same(1, root.get("preUpdate")?);
        assert_same(1, root.get("postUpdate")?);

        // First embedded document was removed but not updated
        assert_same(1, first_embedded.get("postRemove")?);
        assert_same(0, first_embedded.get("preUpdate")?);
        assert_same(0, first_embedded.get("postUpdate")?);

        // Second embedded document was persisted but not updated
        assert_same(1, second_embedded.get("postPersist")?);
        assert_same(0, second_embedded.get("preUpdate")?);
        assert_same(0, second_embedded.get("postUpdate")?);
        Ok(())
    });
}

#[test]
fn testRemoveEvents() {
    run(&TEST, "testRemoveEvents", |this| {
        let root = new(ROOT_EVENT_DOCUMENT, &[])?;
        root.set("name", "root")?;

        root.set("embedded", new(EMBEDDED_EVENT_DOCUMENT, &[])?)?;
        root.get("embedded")?.set("name", "embedded")?;

        this.dm().call("persist", args![root])?;
        this.dm().call("flush", &[])?;

        base::createFailPoint(this, args!["delete", true])?;

        this.dm().call("remove", args![root])?;
        this.dm().call("flush", &[])?;

        assert_same(1, root.get("postRemove")?);
        assert_same(1, root.get("embedded")?.get("postRemove")?);
        Ok(())
    });
}

// Create a document manager with a single host to ensure failpoints target the correct server
fn createTestDocumentManager(this: &Case, _: &[Value]) -> R {
    let config = this.call("getConfiguration", &[])?;
    let client = new(
        CLIENT,
        args![
            base::getUri(this, args![false])?,
            array![],
            array! { "typeMap" => array! { "root" => "array", "document" => "array" } }
        ],
    )?;

    call_static(DOCUMENT_MANAGER, "create", args![client, config])
}

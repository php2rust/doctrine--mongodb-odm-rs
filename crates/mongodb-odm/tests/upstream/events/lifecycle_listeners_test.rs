//! Upstream: doctrine/mongodb-odm tests/Tests/Events/LifecycleListenersTest.php

use crate::php::*;

const MY_EVENT_LISTENER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\MyEventListener";
const EVENTS_PREPERSIST: &str = "prePersist";
const EVENTS_POSTPERSIST: &str = "postPersist";
const EVENTS_PREUPDATE: &str = "preUpdate";
const EVENTS_POSTUPDATE: &str = "postUpdate";
const EVENTS_PRELOAD: &str = "preLoad";
const EVENTS_POSTLOAD: &str = "postLoad";
const EVENTS_PREREMOVE: &str = "preRemove";
const EVENTS_POSTREMOVE: &str = "postRemove";
const TEST_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\TestDocument";
const TEST_EMBEDDED_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\TestEmbeddedDocument";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const TEST_PROFILE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\TestProfile";
const IMAGE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\Image";
const THUMBNAIL: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\Thumbnail";
const EVENTS_POSTCOLLECTIONLOAD: &str = "postCollectionLoad";
const POST_COLLECTION_LOAD_EVENT_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Events\\PostCollectionLoadEventListener";
const BAD_METHOD_CALL_EXCEPTION: &str = "BadMethodCallException";

/// The classes of the file.
pub fn declare() {
    class(MY_EVENT_LISTENER)
        .property(typed_property("called", "array").default(array![]))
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

    // I have no idea why mock with ->withConsecutive didn't work but it was called 1 additional time for whatever reason
    // it may had, exactly same test code with this class instead just works.
    class(POST_COLLECTION_LOAD_EVENT_LISTENER)
        .property(typed_property("at", "int").private().default(0))
        .method("postCollectionLoad", |this, a| {
            let e = param(a, 0);
            {
                let subject = {
                    let old = this.get("at")?;
                    this.set("at", ops::add(&this.get("at")?, &Value::Int(1))?)?;
                    old
                };
                if equal(&subject, 0) {
                    assert_count(0, e.call("getCollection", &[])?);
                } else if equal(&subject, 1) {
                    assert_count(1, e.call("getCollection", &[])?);
                    assert_equals(
                        new(TEST_EMBEDDED_DOCUMENT, args!["For mock at 1"])?,
                        e.call("getCollection", &[])?.at(0)?,
                    );
                } else {
                    return throw(new(
                        BAD_METHOD_CALL_EXCEPTION,
                        args!["This was not expected"],
                    )?);
                }
            }
            Ok(Value::Null)
        })
        .declare();
    class(TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("embedded").attribute(
            "EmbedMany",
            named! { targetDocument: TEST_EMBEDDED_DOCUMENT },
        ))
        .property(property("image").attribute("EmbedOne", named! { targetDocument: IMAGE }))
        .property(
            property("profiles")
                .attribute("ReferenceMany", named! { targetDocument: TEST_PROFILE }),
        )
        .property(
            property("profile").attribute("ReferenceOne", named! { targetDocument: TEST_PROFILE }),
        )
        .declare();
    class(TEST_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param_or(a, 0, "");
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(TEST_PROFILE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("image").attribute("EmbedOne", named! { targetDocument: IMAGE }))
        .declare();
    class(IMAGE)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("thumbnails")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: THUMBNAIL }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(THUMBNAIL)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Events\\LifecycleListenersTest",
    ..TestClass::BASE
};

fn getDocumentManager(this: &Case, _: &[Value]) -> R {
    this.set("listener", new(MY_EVENT_LISTENER, &[])?)?;
    let evm = this.dm().call("getEventManager", &[])?;
    let events = array![
        EVENTS_PREPERSIST,
        EVENTS_POSTPERSIST,
        EVENTS_PREUPDATE,
        EVENTS_POSTUPDATE,
        EVENTS_PRELOAD,
        EVENTS_POSTLOAD,
        EVENTS_PREREMOVE,
        EVENTS_POSTREMOVE
    ];
    evm.call("addEventListener", args![events, this.get("listener")?])?;

    Ok(this.dm())
}

#[test]
fn testLifecycleListeners() {
    run(&TEST, "testLifecycleListeners", |this| {
        let dm = getDocumentManager(this, &[])?;

        let mut test = new(TEST_DOCUMENT, &[])?;
        test.set("name", "test")?;
        dm.call("persist", args![test])?;
        dm.call("flush", &[])?;

        let mut called = array! { EVENTS_PREPERSIST => array![TEST_DOCUMENT], EVENTS_POSTPERSIST => array![TEST_DOCUMENT] };
        assert_equals(&called, this.get("listener")?.get("called")?);
        this.get("listener")?.set("called", array![])?;

        test.write(
            &[property_step("embedded"), at(0)],
            new(TEST_EMBEDDED_DOCUMENT, &[])?,
        )?;
        test.get("embedded")?.at(0)?.set("name", "cool")?;
        dm.call("flush", &[])?;
        dm.call("clear", &[])?;

        called = array! { EVENTS_PREPERSIST => array![TEST_EMBEDDED_DOCUMENT], EVENTS_PREUPDATE => array![TEST_DOCUMENT], EVENTS_POSTUPDATE => array![TEST_DOCUMENT], EVENTS_POSTPERSIST => array![TEST_EMBEDDED_DOCUMENT] };
        assert_equals(&called, this.get("listener")?.get("called")?);
        this.get("listener")?.set("called", array![])?;

        let document = dm.call("find", args![TEST_DOCUMENT, test.get("id")?])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, document.get("embedded")?);
        document.get("embedded")?.call("initialize", &[])?;
        called = array! { EVENTS_PRELOAD => array![TEST_DOCUMENT, TEST_EMBEDDED_DOCUMENT], EVENTS_POSTLOAD => array![TEST_DOCUMENT, TEST_EMBEDDED_DOCUMENT] };
        assert_equals(&called, this.get("listener")?.get("called")?);
        this.get("listener")?.set("called", array![])?;

        document.get("embedded")?.at(0)?.set("name", "changed")?;
        dm.call("flush", &[])?;

        called = array! { EVENTS_PREUPDATE => array![TEST_DOCUMENT, TEST_EMBEDDED_DOCUMENT], EVENTS_POSTUPDATE => array![TEST_DOCUMENT, TEST_EMBEDDED_DOCUMENT] };
        assert_equals(&called, this.get("listener")?.get("called")?);
        this.get("listener")?.set("called", array![])?;

        dm.call("remove", args![document])?;
        dm.call("flush", &[])?;

        called = array! { EVENTS_PREREMOVE => array![TEST_EMBEDDED_DOCUMENT, TEST_DOCUMENT], EVENTS_POSTREMOVE => array![TEST_EMBEDDED_DOCUMENT, TEST_DOCUMENT] };
        assert_equals(&called, this.get("listener")?.get("called")?);
        this.get("listener")?.set("called", array![])?;

        test = new(TEST_DOCUMENT, &[])?;
        test.set("name", "test")?;
        test.write(
            &[property_step("embedded"), at(0)],
            new(TEST_EMBEDDED_DOCUMENT, &[])?,
        )?;
        test.get("embedded")?.at(0)?.set("name", "cool")?;
        dm.call("persist", args![test])?;
        dm.call("flush", &[])?;
        this.get("listener")?.set("called", array![])?;

        test.set("name", "cool")?;
        dm.call("flush", &[])?;

        dm.call("clear", &[])?;

        called = array! { EVENTS_PREUPDATE => array![TEST_DOCUMENT], EVENTS_POSTUPDATE => array![TEST_DOCUMENT] };
        assert_equals(&called, this.get("listener")?.get("called")?);
        this.get("listener")?.set("called", array![])?;
        Ok(())
    });
}

#[test]
fn testMultipleLevelsOfEmbeddedDocsPrePersist() {
    run(
        &TEST,
        "testMultipleLevelsOfEmbeddedDocsPrePersist",
        |this| {
            let dm = getDocumentManager(this, &[])?;

            let mut test = new(TEST_PROFILE, &[])?;
            test.set("name", "test")?;
            test.set("image", new(IMAGE, args!["Test Image"])?)?;
            dm.call("persist", args![test])?;
            dm.call("flush", &[])?;
            dm.call("clear", &[])?;

            test = dm.call("find", args![TEST_PROFILE, test.get("id")?])?;
            this.get("listener")?.set("called", array![])?;

            test.write(
                &[
                    property_step("image"),
                    property_step("thumbnails"),
                    Step::Push,
                ],
                new(THUMBNAIL, args!["Thumbnail #1"])?,
            )?;

            dm.call("flush", &[])?;
            let mut called = array! { EVENTS_PREPERSIST => array![THUMBNAIL], EVENTS_PREUPDATE => array![TEST_PROFILE, IMAGE], EVENTS_POSTUPDATE => array![TEST_PROFILE, IMAGE], EVENTS_POSTPERSIST => array![THUMBNAIL] };
            assert_equals(&called, this.get("listener")?.get("called")?);
            this.get("listener")?.set("called", array![])?;

            test.get("image")?
                .get("thumbnails")?
                .at(0)?
                .set("name", "ok")?;
            dm.call("flush", &[])?;
            called = array! { EVENTS_PREUPDATE => array![TEST_PROFILE, IMAGE, THUMBNAIL], EVENTS_POSTUPDATE => array![TEST_PROFILE, IMAGE, THUMBNAIL] };
            assert_equals(&called, this.get("listener")?.get("called")?);
            this.get("listener")?.set("called", array![])?;
            Ok(())
        },
    );
}

#[test]
fn testChangeToReferenceFieldTriggersEvents() {
    run(&TEST, "testChangeToReferenceFieldTriggersEvents", |this| {
        let dm = getDocumentManager(this, &[])?;
        let mut document = new(TEST_DOCUMENT, &[])?;
        document.set("name", "Maciej")?;
        dm.call("persist", args![document])?;
        let mut profile = new(TEST_PROFILE, &[])?;
        profile.set("name", "github")?;
        dm.call("persist", args![profile])?;
        dm.call("flush", &[])?;
        dm.call("clear", &[])?;
        this.get("listener")?.set("called", array![])?;

        let called = array! { EVENTS_PREUPDATE => array![TEST_DOCUMENT], EVENTS_POSTUPDATE => array![TEST_DOCUMENT] };

        document = dm
            .call("getRepository", args![get_class(args![document])?])?
            .call("find", args![document.get("id")?])?;
        profile = dm
            .call("getRepository", args![get_class(args![profile])?])?
            .call("find", args![profile.get("id")?])?;
        this.get("listener")?.set("called", array![])?;
        document.set("profile", &profile)?;
        dm.call("flush", &[])?;
        dm.call("clear", &[])?;
        assert_equals(&called, this.get("listener")?.get("called")?);
        this.get("listener")?.set("called", array![])?;

        document = dm
            .call("getRepository", args![get_class(args![document])?])?
            .call("find", args![document.get("id")?])?;
        profile = dm
            .call("getRepository", args![get_class(args![profile])?])?
            .call("find", args![profile.get("id")?])?;
        this.get("listener")?.set("called", array![])?;
        document.write(&[property_step("profiles"), Step::Push], &profile)?;
        dm.call("flush", &[])?;
        assert_equals(&called, this.get("listener")?.get("called")?);
        this.get("listener")?.set("called", array![])?;
        Ok(())
    });
}

#[test]
fn testPostCollectionLoad() {
    run(&TEST, "testPostCollectionLoad", |this| {
        let evm = this.dm().call("getEventManager", &[])?;
        evm.call(
            "addEventListener",
            args![
                array![EVENTS_POSTCOLLECTIONLOAD],
                new(POST_COLLECTION_LOAD_EVENT_LISTENER, &[])?
            ],
        )?;

        let mut document = new(TEST_DOCUMENT, &[])?;
        document.set("name", "Maciej")?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![get_class(args![document])?])?
            .call("find", args![document.get("id")?])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, document.get("embedded")?);
        document.get("embedded")?.call(
            "add",
            args![new(TEST_EMBEDDED_DOCUMENT, args!["For mock at 1"])?],
        )?;

        // mock at 0, despite adding postCollectionLoad will have empty collection
        document.get("embedded")?.call("initialize", &[])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![get_class(args![document])?])?
            .call("find", args![document.get("id")?])?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, document.get("embedded")?);
        document.get("embedded")?.call(
            "add",
            args![new(TEST_EMBEDDED_DOCUMENT, args!["Will not be seen"])?],
        )?;

        // mock at 1, collection should have 1 element after
        document.get("embedded")?.call("initialize", &[])?;
        Ok(())
    });
}

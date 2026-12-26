//! Upstream: doctrine/mongodb-odm tests/Tests/Proxy/Factory/ProxyFactoryTest.php

use crate::php::{mocks, test_case as base, *};

const COLLECTION: &str = "MongoDB\\Collection";
const DATABASE: &str = "MongoDB\\Database";
const LOCK_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\LockException";
const CART: &str = "Documents\\Cart";
const EVENTS_DOCUMENTNOTFOUND: &str = "documentNotFound";
const DOCUMENT_NOT_FOUND_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Proxy\\Factory\\DocumentNotFoundListener";
const CLIENT: &str = "MongoDB\\Client";
const DOCUMENT_MANAGER: &str = "Doctrine\\ODM\\MongoDB\\DocumentManager";
const DOCUMENT_WITH_UNMAPPED_PROPERTIES: &str = "Documents\\DocumentWithUnmappedProperties";
const INTERNAL_PROXY: &str = "Doctrine\\ODM\\MongoDB\\Proxy\\InternalProxy";
const GHOST_OBJECT_INTERFACE: &str = "ProxyManager\\Proxy\\GhostObjectInterface";
const DOCUMENT_WITH_STATIC_PROPERTY: &str = "Documents\\DocumentWithStaticProperty";

/// The classes of the file.
pub fn declare() {
    class(DOCUMENT_NOT_FOUND_LISTENER)
        .property(typed_property("closure", "Closure").private())
        .method("__construct", |this, a| {
            let closure_value = param(a, 0);
            this.set("closure", &closure_value)?;

            Ok(Value::Null)
        })
        .method("documentNotFound", |this, a| {
            let event_args = param(a, 0);
            let closure_value = this.get("closure")?;
            closure_value.invoke(args![event_args])?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Proxy\\Factory\\ProxyFactoryTest",
    tear_down: tearDown,
    ..TestClass::BASE
};

#[test]
fn testProxyInitializeWithException() {
    run(&TEST, "testProxyInitializeWithException", |this| {
        this.set("dm", createMockedDocumentManager(this, &[])?)?;

        let collection = mocks::create_mock(COLLECTION);
        let database_value = mocks::create_mock(DATABASE);

        this.get("client")?
            .call("expects", args![mocks::once()])?
            .call("method", args!["getDatabase"])?
            .call("willReturn", args![database_value])?;

        database_value
            .call("expects", args![mocks::once()])?
            .call("method", args!["getCollection"])?
            .call("willReturn", args![collection])?;

        collection
            .call("expects", args![mocks::once()])?
            .call("method", args!["findOne"])?
            .call(
                "willThrowException",
                args![call_static(
                    LOCK_EXCEPTION,
                    "lockFailed",
                    args![Value::Null]
                )?],
            )?;

        let uow = this.dm().call("getUnitOfWork", &[])?;

        let proxy = this.dm().call("getReference", args![CART, "123"])?;
        assert_true(base::isLazyObject(this, args![proxy])?);

        let closure_value = closure(|a| {
            let event_args = param(a, 0);
            fail("DocumentNotFoundListener should not be called");
            Ok(Value::Null)
        });
        this.dm().call("getEventManager", &[])?.call(
            "addEventListener",
            args![
                EVENTS_DOCUMENTNOTFOUND,
                new(DOCUMENT_NOT_FOUND_LISTENER, args![closure_value])?
            ],
        )?;

        let result = (|| -> R<()> {
            this.uow().call("initializeObject", args![proxy])?;
            fail("An exception should have been thrown");
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(thrown) if thrown_is(&thrown, LOCK_EXCEPTION) => {
                let exception_value = exception(&thrown);
                assert_instance_of(LOCK_EXCEPTION, &exception_value);
            }
            Err(thrown) => return Err(thrown),
        }

        uow.call("computeChangeSets", &[])?;

        assert_true(this.uow().call("isUninitializedObject", args![proxy])?);
        Ok(())
    });
}

fn tearDown(_: &Case, _: &[Value]) -> R {
    // db connection is mocked, nothing to clean up
    Ok(Value::Null)
}

fn createMockedDocumentManager(this: &Case, _: &[Value]) -> R {
    let config = this.call("getConfiguration", &[])?;

    this.set("client", mocks::create_mock(CLIENT))?;

    call_static(
        DOCUMENT_MANAGER,
        "create",
        args![this.get("client")?, config],
    )
}

#[test]
fn testCreateProxyForDocumentWithUnmappedProperties() {
    run(
        &TEST,
        "testCreateProxyForDocumentWithUnmappedProperties",
        |this| {
            let proxy = this.dm().call(
                "getReference",
                args![DOCUMENT_WITH_UNMAPPED_PROPERTIES, "123"],
            )?;
            assert_true(base::isLazyObject(this, args![proxy])?);

            // Disable initializer so we can access properties without initialising the object
            if proxy.is(INTERNAL_PROXY) {
                proxy.call("__setInitialized", args![true])?;
            } else if proxy.is(GHOST_OBJECT_INTERFACE) {
                proxy.call("setProxyInitializer", args![Value::Null])?;
            } else if this
                .dm()
                .call("getConfiguration", &[])?
                .call("isNativeLazyObjectEnabled", &[])?
                .is_truthy()
            {
                this.dm()
                    .call("getClassMetadata", args![get_class(args![proxy])?])?
                    .call("getReflectionClass", &[])?
                    .call("markLazyObjectAsInitialized", args![proxy])?;
            }

            assert_same("bar", proxy.get("foo")?);
            Ok(())
        },
    );
}

#[test]
fn testCreateProxyForDocumentWithStaticProperties() {
    run(
        &TEST,
        "testCreateProxyForDocumentWithStaticProperties",
        |this| {
            let proxy = this
                .dm()
                .call("getReference", args![DOCUMENT_WITH_STATIC_PROPERTY, "123"])?;
            assert_true(base::isLazyObject(this, args![proxy])?);

            // Disable initializer so we can access properties without initialising the object
            if proxy.is(INTERNAL_PROXY) {
                proxy.call("__setInitialized", args![true])?;
            } else if proxy.is(GHOST_OBJECT_INTERFACE) {
                proxy.call("setProxyInitializer", args![Value::Null])?;
            } else if this
                .dm()
                .call("getConfiguration", &[])?
                .call("isNativeLazyObjectEnabled", &[])?
                .is_truthy()
            {
                this.dm()
                    .call("getClassMetadata", args![get_class(args![proxy])?])?
                    .call("getReflectionClass", &[])?
                    .call("markLazyObjectAsInitialized", args![proxy])?;
            }

            assert_same("bar", get_static(&text(&get_class(args![proxy])?), "foo"));
            Ok(())
        },
    );
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Tools/ResolveTargetDocumentListenerTest.php

use crate::php::{test_case as base, *};

const RESOLVE_TARGET_DOCUMENT_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tools\\ResolveTargetDocumentListener";
const RESOLVE_TARGET_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\ResolveTargetInterface";
const RESOLVE_TARGET_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\ResolveTargetDocument";
const TARGET_INTERFACE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\TargetInterface";
const TARGET_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\TargetDocument";
const EVENTS_LOADCLASSMETADATA: &str = "loadClassMetadata";
const ABSTRACT_RESOLVE_TARGET: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\AbstractResolveTarget";

/// The classes of the file.
pub fn declare() {
    interface(RESOLVE_TARGET_INTERFACE);
    interface(TARGET_INTERFACE);
    class(ABSTRACT_RESOLVE_TARGET)
        .implements(RESOLVE_TARGET_INTERFACE)
        .is_abstract()
        .declare();
    class(RESOLVE_TARGET_DOCUMENT)
        .extends(ABSTRACT_RESOLVE_TARGET)
        .implements(RESOLVE_TARGET_INTERFACE)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(property("refOne").private().attribute(
            "ReferenceOne",
            named! { targetDocument: RESOLVE_TARGET_INTERFACE },
        ))
        .property(
            property("refMany")
                .private()
                .attribute("ReferenceMany", named! { targetDocument: TARGET_INTERFACE }),
        )
        .property(property("embedOne").private().attribute(
            "EmbedOne",
            named! { targetDocument: RESOLVE_TARGET_INTERFACE },
        ))
        .property(
            property("embedMany")
                .private()
                .attribute("EmbedMany", named! { targetDocument: TARGET_INTERFACE }),
        )
        .method("getId", |this, _| this.get("id"))
        .declare();
    class(TARGET_DOCUMENT)
        .implements(TARGET_INTERFACE)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Tools\\ResolveTargetDocumentListenerTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("listener", new(RESOLVE_TARGET_DOCUMENT_LISTENER, &[])?)?;
    this.set("factory", this.dm().call("getMetadataFactory", &[])?)?;
    Ok(Value::Null)
}

#[test]
fn testResolveTargetDocumentListenerCanResolveTargetDocument() {
    run(
        &TEST,
        "testResolveTargetDocumentListenerCanResolveTargetDocument",
        |this| {
            let evm = this.dm().call("getEventManager", &[])?;

            this.get("listener")?.call(
                "addResolveTargetDocument",
                args![RESOLVE_TARGET_INTERFACE, RESOLVE_TARGET_DOCUMENT, array![]],
            )?;

            this.get("listener")?.call(
                "addResolveTargetDocument",
                args![TARGET_INTERFACE, TARGET_DOCUMENT, array![]],
            )?;

            evm.call(
                "addEventListener",
                args![EVENTS_LOADCLASSMETADATA, this.get("listener")?],
            )?;

            let cm = this
                .dm()
                .call("getClassMetadata", args![RESOLVE_TARGET_DOCUMENT])?;
            let meta = cm.get("associationMappings")?;

            assert_same(
                RESOLVE_TARGET_DOCUMENT,
                meta.at("refOne")?.at("targetDocument")?,
            );
            assert_same(TARGET_DOCUMENT, meta.at("refMany")?.at("targetDocument")?);
            assert_same(
                RESOLVE_TARGET_DOCUMENT,
                meta.at("embedOne")?.at("targetDocument")?,
            );
            assert_same(TARGET_DOCUMENT, meta.at("embedMany")?.at("targetDocument")?);
            Ok(())
        },
    );
}

#[test]
fn testResolveTargetDocumentListenerCanRetrieveTargetDocumentByInterfaceName() {
    run(
        &TEST,
        "testResolveTargetDocumentListenerCanRetrieveTargetDocumentByInterfaceName",
        |this| {
            this.get("listener")?.call(
                "addResolveTargetDocument",
                args![RESOLVE_TARGET_INTERFACE, RESOLVE_TARGET_DOCUMENT, array![]],
            )?;

            this.dm()
                .call("getEventManager", &[])?
                .call("addEventSubscriber", args![this.get("listener")?])?;

            let cm = this
                .get("factory")?
                .call("getMetadataFor", args![RESOLVE_TARGET_INTERFACE])?;

            assert_same(
                this.get("factory")?
                    .call("getMetadataFor", args![RESOLVE_TARGET_DOCUMENT])?,
                &cm,
            );
            Ok(())
        },
    );
}

#[test]
fn testResolveTargetDocumentListenerCanRetrieveTargetDocumentByAbstractClassName() {
    run(
        &TEST,
        "testResolveTargetDocumentListenerCanRetrieveTargetDocumentByAbstractClassName",
        |this| {
            this.get("listener")?.call(
                "addResolveTargetDocument",
                args![ABSTRACT_RESOLVE_TARGET, RESOLVE_TARGET_DOCUMENT, array![]],
            )?;

            this.dm()
                .call("getEventManager", &[])?
                .call("addEventSubscriber", args![this.get("listener")?])?;

            let cm = this
                .get("factory")?
                .call("getMetadataFor", args![ABSTRACT_RESOLVE_TARGET])?;

            assert_same(
                this.get("factory")?
                    .call("getMetadataFor", args![RESOLVE_TARGET_DOCUMENT])?,
                &cm,
            );
            Ok(())
        },
    );
}

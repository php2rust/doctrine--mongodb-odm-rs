//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/TypedPropertiesTest.php

use crate::php::*;

const TYPED_DOCUMENT: &str = "Documents\\TypedDocument";
const TYPED_EMBEDDED_DOCUMENT: &str = "Documents\\TypedEmbeddedDocument";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\TypedPropertiesTest",
    ..TestClass::BASE
};

#[test]
fn testPersistNew() {
    run(&TEST, "testPersistNew", |this| {
        let mut ref_value = new(TYPED_DOCUMENT, &[])?;
        ref_value.set("name", "alcaeus")?;
        this.dm().call("persist", args![ref_value])?;

        let doc = new(TYPED_DOCUMENT, &[])?;
        doc.set("name", "Maciej")?;
        doc.set(
            "embedOne",
            new(TYPED_EMBEDDED_DOCUMENT, args!["The answer", 42])?,
        )?;
        doc.set("referenceOne", &ref_value)?;
        doc.call("getEmbedMany", &[])?.call(
            "add",
            args![new(TYPED_EMBEDDED_DOCUMENT, args!["Lucky number", 7])?],
        )?;
        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        ref_value = this
            .dm()
            .call("find", args![TYPED_DOCUMENT, ref_value.get("id")?])?;
        let saved = this
            .dm()
            .call("find", args![TYPED_DOCUMENT, doc.get("id")?])?;

        assert_equals(doc.get("id")?, saved.get("id")?);
        assert_same(doc.get("name")?, saved.get("name")?);
        assert_equals(doc.get("embedOne")?, saved.get("embedOne")?);
        assert_same(&ref_value, saved.get("referenceOne")?);
        assert_equals(
            doc.call("getEmbedMany", &[])?.call("getValues", &[])?,
            saved.call("getEmbedMany", &[])?.call("getValues", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testMerge() {
    run(&TEST, "testMerge", |this| {
        let ref_value = new(TYPED_DOCUMENT, &[])?;
        ref_value.set("name", "alcaeus")?;
        this.dm().call("persist", args![ref_value])?;

        let doc = new(TYPED_DOCUMENT, &[])?;
        doc.set("id", text(&new(OBJECT_ID, &[])?))?;
        doc.set("name", "Maciej")?;
        doc.set(
            "embedOne",
            new(TYPED_EMBEDDED_DOCUMENT, args!["The answer", 42])?,
        )?;
        doc.set("referenceOne", &ref_value)?;
        doc.call("getEmbedMany", &[])?.call(
            "add",
            args![new(TYPED_EMBEDDED_DOCUMENT, args!["Lucky number", 7])?],
        )?;

        let merged = this.dm().call("merge", args![doc])?;

        assert_equals(doc.get("id")?, merged.get("id")?);
        assert_same(doc.get("name")?, merged.get("name")?);
        assert_equals(doc.get("embedOne")?, merged.get("embedOne")?);
        assert_equals(doc.get("referenceOne")?, merged.get("referenceOne")?);
        assert_equals(
            doc.call("getEmbedMany", &[])?.call("getValues", &[])?,
            merged.call("getEmbedMany", &[])?.call("getValues", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testMergeWithUninitializedAssociations() {
    run(&TEST, "testMergeWithUninitializedAssociations", |this| {
        let doc = new(TYPED_DOCUMENT, &[])?;
        doc.set("id", text(&new(OBJECT_ID, &[])?))?;
        doc.set("name", "Maciej")?;
        doc.call("getEmbedMany", &[])?.call(
            "add",
            args![new(TYPED_EMBEDDED_DOCUMENT, args!["Lucky number", 7])?],
        )?;

        let merged = this.dm().call("merge", args![doc])?;

        assert_equals(doc.get("id")?, merged.get("id")?);
        assert_same(doc.get("name")?, merged.get("name")?);
        assert_equals(
            doc.call("getEmbedMany", &[])?.call("getValues", &[])?,
            merged.call("getEmbedMany", &[])?.call("getValues", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testProxying() {
    run(&TEST, "testProxying", |this| {
        let doc = new(TYPED_DOCUMENT, &[])?;
        doc.set("name", "Maciej")?;
        doc.set(
            "embedOne",
            new(TYPED_EMBEDDED_DOCUMENT, args!["The answer", 42])?,
        )?;
        doc.call("getEmbedMany", &[])?.call(
            "add",
            args![new(TYPED_EMBEDDED_DOCUMENT, args!["Lucky number", 7])?],
        )?;
        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let proxy = this
            .dm()
            .call("getReference", args![TYPED_DOCUMENT, doc.get("id")?])?;

        assert_equals(doc.get("id")?, proxy.get("id")?);
        assert_same(doc.get("name")?, proxy.get("name")?);
        assert_equals(doc.get("embedOne")?, proxy.get("embedOne")?);
        assert_equals(
            doc.call("getEmbedMany", &[])?.call("getValues", &[])?,
            proxy.call("getEmbedMany", &[])?.call("getValues", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testNullableProperties() {
    run(&TEST, "testNullableProperties", |this| {
        let doc = new(TYPED_DOCUMENT, &[])?;
        doc.set("name", "webmozart")?;
        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let saved = this
            .dm()
            .call("find", args![TYPED_DOCUMENT, doc.get("id")?])?;

        assert_null(saved.get("nullableEmbedOne")?);
        assert_null(saved.get("initializedNullableEmbedOne")?);
        assert_null(saved.get("nullableReferenceOne")?);
        assert_null(saved.get("initializedNullableReferenceOne")?);
        Ok(())
    });
}

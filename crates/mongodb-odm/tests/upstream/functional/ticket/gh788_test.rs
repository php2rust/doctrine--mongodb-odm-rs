//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH788Test.php

use crate::php::*;

const GH788_DOCUMENT_LISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788DocumentListed";
const GH788_DOCUMENT_UNLISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788DocumentUnlisted";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const GH788_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788Document";
const GH788_EXTERN_EMBED_LISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788ExternEmbedListed";
const GH788_EXTERN_EMBED_UNLISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788ExternEmbedUnlisted";
const GH788_INLINE_EMBED_LISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788InlineEmbedListed";
const GH788_INLINE_EMBED_UNLISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788InlineEmbedUnlisted";
const GH788_EXTERN_REF_LISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788ExternRefListed";
const GH788_EXTERN_REF_UNLISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788ExternRefUnlisted";
const GH788_INLINE_REF_LISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788InlineRefListed";
const GH788_INLINE_REF_UNLISTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788InlineRefUnlisted";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH788_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("externEmbedMany")
            .attribute("EmbedMany", named! { targetDocument: GH788_EXTERN_EMBED_LISTED }))
        .property(property("externEmbedOne")
            .attribute("EmbedOne", named! { targetDocument: GH788_EXTERN_EMBED_LISTED }))
        .property(property("externRefMany")
            .attribute("ReferenceMany", named! { targetDocument: GH788_EXTERN_REF_LISTED, cascade: "all" }))
        .property(property("externRefOne")
            .attribute("ReferenceOne", named! { targetDocument: GH788_EXTERN_REF_LISTED, cascade: "all" }))
        .property(property("inlineEmbedMany")
            .attribute("EmbedMany", named! { discriminatorField: "type", discriminatorMap: array! { "b" => GH788_INLINE_EMBED_LISTED } }))
        .property(property("inlineEmbedOne")
            .attribute("EmbedOne", named! { discriminatorField: "type", discriminatorMap: array! { "b" => GH788_INLINE_EMBED_LISTED } }))
        .property(property("inlineRefMany")
            .attribute("ReferenceMany", named! { discriminatorField: "type", discriminatorMap: array! { "c" => GH788_INLINE_REF_LISTED }, cascade: "all" }))
        .property(property("inlineRefOne")
            .attribute("ReferenceOne", named! { discriminatorField: "type", discriminatorMap: array! { "c" => GH788_INLINE_REF_LISTED }, cascade: "all" }))
        .property(property("noTargetEmbedMany")
            .attribute("EmbedMany", named! {}))
        .property(property("noTargetEmbedOne")
            .attribute("EmbedOne", named! {}))
        .property(property("noTargetRefMany")
            .attribute("ReferenceMany", named! { cascade: "all" }))
        .property(property("noTargetRefOne")
            .attribute("ReferenceOne", named! { cascade: "all" }))
        .method("__construct", |this, _| {
        this.set("externEmbedMany", new(ARRAY_COLLECTION, &[])?)?;
        this.set("externRefMany", new(ARRAY_COLLECTION, &[])?)?;
        this.set("inlineEmbedMany", new(ARRAY_COLLECTION, &[])?)?;
        this.set("inlineRefMany", new(ARRAY_COLLECTION, &[])?)?;
        this.set("noTargetEmbedMany", new(ARRAY_COLLECTION, &[])?)?;
        this.set("noTargetRefMany", new(ARRAY_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .declare();
    class(GH788_DOCUMENT_LISTED)
        .extends(GH788_DOCUMENT)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "a" => GH788_DOCUMENT_LISTED } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH788_DOCUMENT_UNLISTED)
        .extends(GH788_DOCUMENT_LISTED)
        .attribute("Document", named! {})
        .declare();
    class(GH788_INLINE_EMBED_LISTED)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH788_INLINE_EMBED_UNLISTED)
        .extends(GH788_INLINE_EMBED_LISTED)
        .attribute("EmbeddedDocument", named! {})
        .declare();
    class(GH788_INLINE_REF_LISTED)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH788_INLINE_REF_UNLISTED)
        .extends(GH788_INLINE_REF_LISTED)
        .attribute("Document", named! {})
        .declare();
    class(GH788_EXTERN_EMBED_LISTED)
        .attribute("EmbeddedDocument", named! {})
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "d" => GH788_EXTERN_EMBED_LISTED } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH788_EXTERN_EMBED_UNLISTED)
        .extends(GH788_EXTERN_EMBED_LISTED)
        .attribute("Document", named! {})
        .declare();
    class(GH788_EXTERN_REF_LISTED)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "e" => GH788_EXTERN_REF_LISTED } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH788_EXTERN_REF_UNLISTED)
        .extends(GH788_EXTERN_REF_LISTED)
        .attribute("Document", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH788Test",
    ..TestClass::BASE
};

#[test]
fn testDocumentWithDiscriminatorMap() {
    run(&TEST, "testDocumentWithDiscriminatorMap", |this| {
        let listed = new(GH788_DOCUMENT_LISTED, &[])?;
        listed.set("name", "listed")?;

        let unlisted = new(GH788_DOCUMENT_UNLISTED, &[])?;
        unlisted.set("name", "unlisted")?;

        this.dm().call("persist", args![listed])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let doc = this
            .dm()
            .call("find", args![get_class(args![listed])?, listed.get("id")?])?;
        assert_instance_of(GH788_DOCUMENT_LISTED, &doc);
        assert_equals("listed", doc.get("name")?);

        this.dm().call("persist", args![unlisted])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(format!(
                "Document class \"{}\" is unlisted in the discriminator map.",
                GH788_DOCUMENT_UNLISTED
            ))
            .thrown_by(|| {
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testEmbedManyWithExternalDiscriminatorMap() {
    run(&TEST, "testEmbedManyWithExternalDiscriminatorMap", |this| {
        let mut doc = new(GH788_DOCUMENT, &[])?;

        let listed = new(GH788_EXTERN_EMBED_LISTED, &[])?;
        listed.set("name", "listed")?;
        doc.write(&[property_step("externEmbedMany"), Step::Push], &listed)?;

        let unlisted = new(GH788_EXTERN_EMBED_UNLISTED, &[])?;
        unlisted.set("name", "unlisted")?;
        doc.write(&[property_step("externEmbedMany"), Step::Push], &unlisted)?;

        this.dm().call("persist", args![doc])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(format!(
                "Document class \"{}\" is unlisted in the discriminator map.",
                GH788_EXTERN_EMBED_UNLISTED
            ))
            .thrown_by(|| {
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testEmbedManyWithInlineDiscriminatorMap() {
    run(&TEST, "testEmbedManyWithInlineDiscriminatorMap", |this| {
        let mut doc = new(GH788_DOCUMENT, &[])?;

        let listed = new(GH788_INLINE_EMBED_LISTED, &[])?;
        listed.set("name", "listed")?;
        doc.write(&[property_step("inlineEmbedMany"), Step::Push], &listed)?;

        let unlisted = new(GH788_INLINE_EMBED_UNLISTED, &[])?;
        unlisted.set("name", "unlisted")?;
        doc.write(&[property_step("inlineEmbedMany"), Step::Push], &unlisted)?;

        this.dm().call("persist", args![doc])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(format!(
                "Document class \"{}\" is unlisted in the discriminator map.",
                GH788_INLINE_EMBED_UNLISTED
            ))
            .thrown_by(|| {
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testEmbedManyWithNoTargetAndExternalDiscriminatorMap() {
    run(
        &TEST,
        "testEmbedManyWithNoTargetAndExternalDiscriminatorMap",
        |this| {
            let mut doc = new(GH788_DOCUMENT, &[])?;

            let listed = new(GH788_EXTERN_EMBED_LISTED, &[])?;
            listed.set("name", "listed")?;
            doc.write(&[property_step("noTargetEmbedMany"), Step::Push], &listed)?;

            let unlisted = new(GH788_EXTERN_EMBED_UNLISTED, &[])?;
            unlisted.set("name", "unlisted")?;
            doc.write(&[property_step("noTargetEmbedMany"), Step::Push], &unlisted)?;

            this.dm().call("persist", args![doc])?;
            expect_exception(MAPPING_EXCEPTION)
                .message(format!(
                    "Document class \"{}\" is unlisted in the discriminator map.",
                    GH788_EXTERN_EMBED_UNLISTED
                ))
                .thrown_by(|| {
                    this.dm().call("flush", &[])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testEmbedOneWithExternalDiscriminatorMap() {
    run(&TEST, "testEmbedOneWithExternalDiscriminatorMap", |this| {
        let doc = new(GH788_DOCUMENT, &[])?;

        let unlisted = new(GH788_EXTERN_EMBED_UNLISTED, &[])?;
        unlisted.set("name", "unlisted")?;
        doc.set("externEmbedOne", &unlisted)?;

        this.dm().call("persist", args![doc])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(format!(
                "Document class \"{}\" is unlisted in the discriminator map.",
                GH788_EXTERN_EMBED_UNLISTED
            ))
            .thrown_by(|| {
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testEmbedOneWithInlineDiscriminatorMap() {
    run(&TEST, "testEmbedOneWithInlineDiscriminatorMap", |this| {
        let doc = new(GH788_DOCUMENT, &[])?;

        let unlisted = new(GH788_INLINE_EMBED_UNLISTED, &[])?;
        unlisted.set("name", "unlisted")?;
        doc.set("inlineEmbedOne", &unlisted)?;

        this.dm().call("persist", args![doc])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(format!(
                "Document class \"{}\" is unlisted in the discriminator map.",
                GH788_INLINE_EMBED_UNLISTED
            ))
            .thrown_by(|| {
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testEmbedOneWithNoTargetAndExternalDiscriminatorMap() {
    run(
        &TEST,
        "testEmbedOneWithNoTargetAndExternalDiscriminatorMap",
        |this| {
            let doc = new(GH788_DOCUMENT, &[])?;

            let unlisted = new(GH788_EXTERN_EMBED_UNLISTED, &[])?;
            unlisted.set("name", "unlisted")?;
            doc.set("noTargetEmbedOne", &unlisted)?;

            this.dm().call("persist", args![doc])?;
            expect_exception(MAPPING_EXCEPTION)
                .message(format!(
                    "Document class \"{}\" is unlisted in the discriminator map.",
                    GH788_EXTERN_EMBED_UNLISTED
                ))
                .thrown_by(|| {
                    this.dm().call("flush", &[])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testRefManyWithExternalDiscriminatorMap() {
    run(&TEST, "testRefManyWithExternalDiscriminatorMap", |this| {
        let mut doc = new(GH788_DOCUMENT, &[])?;

        let listed = new(GH788_EXTERN_REF_LISTED, &[])?;
        listed.set("name", "listed")?;
        doc.write(&[property_step("externRefMany"), Step::Push], &listed)?;

        let unlisted = new(GH788_EXTERN_REF_UNLISTED, &[])?;
        unlisted.set("name", "unlisted")?;
        doc.write(&[property_step("externRefMany"), Step::Push], &unlisted)?;

        this.dm().call("persist", args![doc])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(format!(
                "Document class \"{}\" is unlisted in the discriminator map.",
                GH788_EXTERN_REF_UNLISTED
            ))
            .thrown_by(|| {
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testRefManyWithInlineDiscriminatorMap() {
    run(&TEST, "testRefManyWithInlineDiscriminatorMap", |this| {
        let mut doc = new(GH788_DOCUMENT, &[])?;

        let listed = new(GH788_INLINE_REF_LISTED, &[])?;
        listed.set("name", "listed")?;
        doc.write(&[property_step("inlineRefMany"), Step::Push], &listed)?;

        let unlisted = new(GH788_INLINE_REF_UNLISTED, &[])?;
        unlisted.set("name", "unlisted")?;
        doc.write(&[property_step("inlineRefMany"), Step::Push], &unlisted)?;

        this.dm().call("persist", args![doc])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(format!(
                "Document class \"{}\" is unlisted in the discriminator map.",
                GH788_INLINE_REF_UNLISTED
            ))
            .thrown_by(|| {
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testRefManyWithNoTargetAndExternalDiscriminatorMap() {
    run(
        &TEST,
        "testRefManyWithNoTargetAndExternalDiscriminatorMap",
        |this| {
            let mut doc = new(GH788_DOCUMENT, &[])?;

            let listed = new(GH788_EXTERN_REF_LISTED, &[])?;
            listed.set("name", "listed")?;
            doc.write(&[property_step("noTargetRefMany"), Step::Push], &listed)?;

            let unlisted = new(GH788_EXTERN_REF_UNLISTED, &[])?;
            unlisted.set("name", "unlisted")?;
            doc.write(&[property_step("noTargetRefMany"), Step::Push], &unlisted)?;

            this.dm().call("persist", args![doc])?;
            expect_exception(MAPPING_EXCEPTION)
                .message(format!(
                    "Document class \"{}\" is unlisted in the discriminator map.",
                    GH788_EXTERN_REF_UNLISTED
                ))
                .thrown_by(|| {
                    this.dm().call("flush", &[])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testRefOneWithExternalDiscriminatorMap() {
    run(&TEST, "testRefOneWithExternalDiscriminatorMap", |this| {
        let doc = new(GH788_DOCUMENT, &[])?;

        let unlisted = new(GH788_EXTERN_REF_UNLISTED, &[])?;
        unlisted.set("name", "unlisted")?;
        doc.set("externRefOne", &unlisted)?;

        this.dm().call("persist", args![doc])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(format!(
                "Document class \"{}\" is unlisted in the discriminator map.",
                GH788_EXTERN_REF_UNLISTED
            ))
            .thrown_by(|| {
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testRefOneWithInlineDiscriminatorMap() {
    run(&TEST, "testRefOneWithInlineDiscriminatorMap", |this| {
        let doc = new(GH788_DOCUMENT, &[])?;

        let unlisted = new(GH788_INLINE_REF_UNLISTED, &[])?;
        unlisted.set("name", "unlisted")?;
        doc.set("inlineRefOne", &unlisted)?;

        this.dm().call("persist", args![doc])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(format!(
                "Document class \"{}\" is unlisted in the discriminator map.",
                GH788_INLINE_REF_UNLISTED
            ))
            .thrown_by(|| {
                this.dm().call("flush", &[])?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testRefOneWithNoTargetAndExternalDiscriminatorMap() {
    run(
        &TEST,
        "testRefOneWithNoTargetAndExternalDiscriminatorMap",
        |this| {
            let doc = new(GH788_DOCUMENT, &[])?;

            let unlisted = new(GH788_EXTERN_REF_UNLISTED, &[])?;
            unlisted.set("name", "unlisted")?;
            doc.set("noTargetRefOne", &unlisted)?;

            this.dm().call("persist", args![doc])?;
            expect_exception(MAPPING_EXCEPTION)
                .message(format!(
                    "Document class \"{}\" is unlisted in the discriminator map.",
                    GH788_EXTERN_REF_UNLISTED
                ))
                .thrown_by(|| {
                    this.dm().call("flush", &[])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

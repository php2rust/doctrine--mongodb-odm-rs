//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1962Test.php

use crate::php::*;

const GH1962_SUPERCLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962Superclass";
const GH1962_BAR_SUPERCLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962BarSuperclass";
const GH1962_FOO_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962FooDocument";
const GH1962_BAR_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962BarDocument";
const GH1962_BAZ_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962BazDocument";
const GH1962_FOO_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962FooDocumentWithoutDiscriminatorMap";
const GH1962_BAR_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962BarDocumentWithoutDiscriminatorMap";
const GH1962_BAZ_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962BazDocumentWithoutDiscriminatorMap";
const GH1962_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962SuperclassWithoutDiscriminatorMap";
const GH1962_BAR_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962BarSuperclassWithoutDiscriminatorMap";

/// The classes of the file.
pub fn declare() {
    class(GH1962_SUPERCLASS)
        .attribute("MappedSuperclass", named! {})
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorMap", named! { value: array! { "foo" => GH1962_FOO_DOCUMENT, "bar" => GH1962_BAR_DOCUMENT, "baz" => GH1962_BAZ_DOCUMENT } })
        .property(property("id")
            .attribute("Id", named! {}))
        .declare();
    class(GH1962_FOO_DOCUMENT)
        .extends(GH1962_SUPERCLASS)
        .attribute("Document", named! {})
        .declare();
    class(GH1962_BAR_SUPERCLASS)
        .extends(GH1962_SUPERCLASS)
        .attribute("MappedSuperclass", named! {})
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "bar" => GH1962_BAR_DOCUMENT, "baz" => GH1962_BAZ_DOCUMENT } },
        )
        .declare();
    class(GH1962_BAR_DOCUMENT)
        .extends(GH1962_BAR_SUPERCLASS)
        .attribute("Document", named! {})
        .declare();
    class(GH1962_BAZ_DOCUMENT)
        .extends(GH1962_BAR_SUPERCLASS)
        .attribute("Document", named! {})
        .declare();
    class(GH1962_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP)
        .attribute("MappedSuperclass", named! {})
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(GH1962_FOO_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP)
        .extends(GH1962_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP)
        .attribute("Document", named! {})
        .declare();
    class(GH1962_BAR_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP)
        .extends(GH1962_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP)
        .attribute("MappedSuperclass", named! {})
        .declare();
    class(GH1962_BAR_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP)
        .extends(GH1962_BAR_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP)
        .attribute("Document", named! {})
        .declare();
    class(GH1962_BAZ_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP)
        .extends(GH1962_BAR_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP)
        .attribute("Document", named! {})
        .attribute(
            "DiscriminatorValue",
            named! { value: GH1962_BAZ_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP },
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1962Test",
    ..TestClass::BASE
};

#[test]
fn testDiscriminatorMaps() {
    run(&TEST, "testDiscriminatorMaps", |this| {
        let mut metadata = this
            .dm()
            .call("getClassMetadata", args![GH1962_SUPERCLASS])?;
        assert_count(3, metadata.get("discriminatorMap")?);

        metadata = this
            .dm()
            .call("getClassMetadata", args![GH1962_BAR_SUPERCLASS])?;
        assert_count(2, metadata.get("discriminatorMap")?);
        Ok(())
    });
}

#[test]
fn testFetchingDiscriminatedDocuments() {
    run(&TEST, "testFetchingDiscriminatedDocuments", |this| {
        let foo = new(GH1962_FOO_DOCUMENT, &[])?;
        let bar = new(GH1962_BAR_DOCUMENT, &[])?;
        let baz = new(GH1962_BAZ_DOCUMENT, &[])?;

        this.dm().call("persist", args![foo])?;
        this.dm().call("persist", args![bar])?;
        this.dm().call("persist", args![baz])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_count(
            3,
            this.dm()
                .call("getRepository", args![GH1962_SUPERCLASS])?
                .call("findAll", &[])?,
        );
        assert_count(
            2,
            this.dm()
                .call("getRepository", args![GH1962_BAR_SUPERCLASS])?
                .call("findAll", &[])?,
        );

        assert_count(
            1,
            this.dm()
                .call("getRepository", args![GH1962_FOO_DOCUMENT])?
                .call("findAll", &[])?,
        );
        assert_count(
            1,
            this.dm()
                .call("getRepository", args![GH1962_BAR_DOCUMENT])?
                .call("findAll", &[])?,
        );
        assert_count(
            1,
            this.dm()
                .call("getRepository", args![GH1962_BAZ_DOCUMENT])?
                .call("findAll", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testFetchingDiscriminatedDocumentsWithoutDiscriminatorMap() {
    run(
        &TEST,
        "testFetchingDiscriminatedDocumentsWithoutDiscriminatorMap",
        |this| {
            let foo = new(GH1962_FOO_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP, &[])?;
            let bar = new(GH1962_BAR_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP, &[])?;
            let baz = new(GH1962_BAZ_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP, &[])?;

            this.dm().call("persist", args![foo])?;
            this.dm().call("persist", args![bar])?;
            this.dm().call("persist", args![baz])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            // Since the extending superclass does not know about its child classes,
            // it will yield the same results as querying for the parent class
            // Without discriminator maps, only leafs in the inheritance tree will
            // use a discriminator value in the query
            assert_count(
                3,
                this.dm()
                    .call(
                        "getRepository",
                        args![GH1962_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP],
                    )?
                    .call("findAll", &[])?,
            );
            assert_count(
                3,
                this.dm()
                    .call(
                        "getRepository",
                        args![GH1962_BAR_SUPERCLASS_WITHOUT_DISCRIMINATOR_MAP],
                    )?
                    .call("findAll", &[])?,
            );

            assert_count(
                3,
                this.dm()
                    .call(
                        "getRepository",
                        args![GH1962_FOO_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP],
                    )?
                    .call("findAll", &[])?,
            );
            assert_count(
                3,
                this.dm()
                    .call(
                        "getRepository",
                        args![GH1962_BAR_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP],
                    )?
                    .call("findAll", &[])?,
            );
            assert_count(
                1,
                this.dm()
                    .call(
                        "getRepository",
                        args![GH1962_BAZ_DOCUMENT_WITHOUT_DISCRIMINATOR_MAP],
                    )?
                    .call("findAll", &[])?,
            );
            Ok(())
        },
    );
}

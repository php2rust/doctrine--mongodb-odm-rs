//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/CustomCollectionsTest.php

use crate::php::*;

const DOCUMENT_WITH_CUSTOM_COLLECTION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentWithCustomCollection";
const MY_EMBEDS_COLLECTION: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MyEmbedsCollection";
const MY_DOCUMENTS_COLLECTION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MyDocumentsCollection";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const STD_CLASS: &str = "stdClass";
const CLASS_METADATA_TEST_UTIL: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ClassMetadataTestUtil";
const PERSISTENT_COLLECTION_INTERFACE: &str =
    "Doctrine\\ODM\\MongoDB\\PersistentCollection\\PersistentCollectionInterface";
const EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedDocumentInCustomCollection";
const PERSISTENT_COLLECTION: &str = "Doctrine\\ODM\\MongoDB\\PersistentCollection";
const FILE: &str = "Documents\\File";
const PROFILE_NOTIFY: &str = "Documents\\ProfileNotify";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(DOCUMENT_WITH_CUSTOM_COLLECTION)
        .attribute("Document", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("coll")
            .attribute("EmbedMany", named! { collectionClass: MY_EMBEDS_COLLECTION, targetDocument: EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION }))
        .property(property("boring")
            .attribute("EmbedMany", named! { targetDocument: EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION }))
        .property(property("refMany")
            .attribute("ReferenceMany", named! { collectionClass: MY_DOCUMENTS_COLLECTION, orphanRemoval: true, targetDocument: DOCUMENT_WITH_CUSTOM_COLLECTION }))
        .property(property("inverseRefMany")
            .attribute("ReferenceMany", named! { collectionClass: "\\Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MyDocumentsCollection", mappedBy: "refMany", targetDocument: DOCUMENT_WITH_CUSTOM_COLLECTION }))
        .method("__construct", |this, _| {
        this.set("boring", new(ARRAY_COLLECTION, &[])?)?;
        this.set("coll", new(MY_EMBEDS_COLLECTION, &[])?)?;
        this.set("refMany", new(MY_DOCUMENTS_COLLECTION, &[])?)?;
        this.set("inverseRefMany", new(MY_DOCUMENTS_COLLECTION, &[])?)?;
        Ok(Value::Null)
    })
        .declare();
    class(EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("enabled").attribute("Field", named! { r#type: "bool" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let enabled = param(a, 1);
            this.set("name", &name)?;
            this.set("enabled", &enabled)?;
            Ok(Value::Null)
        })
        .declare();
    class(MY_EMBEDS_COLLECTION)
        .extends(ARRAY_COLLECTION)
        .method("getByName", |this, a| {
            let name = param(a, 0);
            this.call(
                "filter",
                args![{
                    let name = name.clone();
                    closure(move |a| {
                        let item = param(a, 0);
                        Ok(Value::Bool(identical(item.get("name")?, &name)))
                    })
                }],
            )
        })
        .method("getEnabled", |this, _| {
            this.call(
                "filter",
                args![closure(|a| {
                    let item = param(a, 0);
                    item.get("enabled")
                })],
            )
        })
        .method("move", |this, a| {
            let i = param(a, 0);
            let j = param(a, 1);
            let tmp = this.call("get", args![i])?;
            this.call("set", args![i, this.call("get", args![j])?])?;
            this.call("set", args![j, tmp])?;
            Ok(Value::Null)
        })
        .method("nothingReally", |_, _| Ok(Value::Null))
        .declare();
    class(MY_DOCUMENTS_COLLECTION)
        .extends(ARRAY_COLLECTION)
        .method("havingEmbeds", |this, _| {
            this.call(
                "filter",
                args![closure(|a| {
                    let item = param(a, 0);
                    item.get("coll")?.call("count", &[])
                })],
            )
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\CustomCollectionsTest",
    ..TestClass::BASE
};

#[test]
fn testMappingNamespaceIsAdded() {
    run(&TEST, "testMappingNamespaceIsAdded", |this| {
        let d = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        let cm = this
            .dm()
            .call("getClassMetadata", args![get_class(args![d])?])?;
        assert_same(
            MY_EMBEDS_COLLECTION,
            cm.get("fieldMappings")?.at("coll")?.at("collectionClass")?,
        );
        Ok(())
    });
}

#[test]
fn testLeadingBackslashIsRemoved() {
    run(&TEST, "testLeadingBackslashIsRemoved", |this| {
        let d = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        let cm = this
            .dm()
            .call("getClassMetadata", args![get_class(args![d])?])?;
        assert_same(
            MY_DOCUMENTS_COLLECTION,
            cm.get("fieldMappings")?
                .at("inverseRefMany")?
                .at("collectionClass")?,
        );
        Ok(())
    });
}

#[test]
fn testCollectionClassHasToImplementCommonInterface() {
    run(
        &TEST,
        "testCollectionClassHasToImplementCommonInterface",
        |_| {
            let cm = new(CLASS_METADATA, args!["stdClass"])?;
            expect_exception(MAPPING_EXCEPTION).message(format!("stdClass used as custom collection class for stdClass::assoc has to implement Doctrine\\Common\\Collections\\Collection interface.")).thrown_by(|| {
                cm.call("mapField", args![array! { "fieldName" => "assoc", "reference" => true, "type" => "many", "collectionClass" => STD_CLASS }])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testGeneratedClassExtendsBaseCollection() {
    run(&TEST, "testGeneratedClassExtendsBaseCollection", |this| {
        let coll = new(MY_EMBEDS_COLLECTION, &[])?;
        let pcoll = this
            .dm()
            .call("getConfiguration", &[])?
            .call("getPersistentCollectionFactory", &[])?
            .call(
                "create",
                args![
                    this.dm(),
                    call_static(
                        CLASS_METADATA_TEST_UTIL,
                        "getFieldMapping",
                        args![array! { "collectionClass" => MY_EMBEDS_COLLECTION }]
                    )?,
                    coll
                ],
            )?;
        assert_instance_of(PERSISTENT_COLLECTION_INTERFACE, &pcoll);
        assert_instance_of(MY_EMBEDS_COLLECTION, &pcoll);
        assert_same(&coll, pcoll.call("unwrap", &[])?);
        Ok(())
    });
}

#[test]
fn testEmbedMany() {
    run(&TEST, "testEmbedMany", |this| {
        let mut d = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        d.get("coll")?.call(
            "add",
            args![new(
                EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION,
                args!["#1", true]
            )?],
        )?;
        d.get("coll")?.call(
            "add",
            args![new(
                EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION,
                args!["#2", false]
            )?],
        )?;
        d.get("boring")?.call(
            "add",
            args![new(
                EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION,
                args!["#1", true]
            )?],
        )?;
        d.get("boring")?.call(
            "add",
            args![new(
                EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION,
                args!["#2", false]
            )?],
        )?;
        this.dm().call("persist", args![d])?;
        this.dm().call("flush", &[])?;

        assert_not_instance_of(PERSISTENT_COLLECTION, d.get("coll")?);
        assert_instance_of(MY_EMBEDS_COLLECTION, d.get("coll")?);
        assert_instance_of(PERSISTENT_COLLECTION, d.get("boring")?);

        this.dm().call("clear", &[])?;
        d = this
            .dm()
            .call("find", args![get_class(args![d])?, d.get("id")?])?;

        assert_not_instance_of(PERSISTENT_COLLECTION, d.get("coll")?);
        assert_instance_of(MY_EMBEDS_COLLECTION, d.get("coll")?);
        assert_count(1, d.get("coll")?.call("getEnabled", &[])?);
        assert_count(1, d.get("coll")?.call("getByName", args!["#1"])?);

        assert_instance_of(PERSISTENT_COLLECTION, d.get("boring")?);
        assert_count(2, d.get("boring")?);
        Ok(())
    });
}

#[test]
fn testReferenceMany() {
    run(&TEST, "testReferenceMany", |this| {
        let d = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        d.get("coll")?.call(
            "add",
            args![new(
                EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION,
                args!["#1", true]
            )?],
        )?;
        this.dm().call("persist", args![d])?;
        let mut d2 = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        d2.get("refMany")?.call("add", args![d])?;
        this.dm().call("persist", args![d2])?;
        let d3 = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        this.dm().call("persist", args![d3])?;
        d2.get("refMany")?.call("add", args![d3])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        d2 = this
            .dm()
            .call("find", args![get_class(args![d2])?, d2.get("id")?])?;
        assert_not_instance_of(PERSISTENT_COLLECTION, d2.get("refMany")?);
        assert_instance_of(MY_DOCUMENTS_COLLECTION, d2.get("refMany")?);
        assert_count(2, d2.get("refMany")?);
        assert_count(1, d2.get("refMany")?.call("havingEmbeds", &[])?);
        Ok(())
    });
}

#[test]
fn testInverseSideOfReferenceMany() {
    run(&TEST, "testInverseSideOfReferenceMany", |this| {
        let d = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        this.dm().call("persist", args![d])?;
        let mut d2 = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        d2.get("refMany")?.call("add", args![d])?;
        this.dm().call("persist", args![d2])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        d2 = this
            .dm()
            .call("find", args![get_class(args![d2])?, d2.get("id")?])?;
        assert_not_instance_of(PERSISTENT_COLLECTION, d2.get("inverseRefMany")?);
        assert_instance_of(MY_DOCUMENTS_COLLECTION, d2.get("inverseRefMany")?);
        Ok(())
    });
}

#[test]
fn testModifyingCollectionByCustomMethod() {
    run(&TEST, "testModifyingCollectionByCustomMethod", |this| {
        let mut e1 = Value::Null;
        let mut e2 = Value::Null;
        let mut d = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        d.get("coll")?.call(
            "add",
            args![{
                e1 = new(EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION, args!["#1", true])?;
                e1.clone()
            }],
        )?;
        d.get("coll")?.call(
            "add",
            args![{
                e2 = new(EMBEDDED_DOCUMENT_IN_CUSTOM_COLLECTION, args!["#2", false])?;
                e2.clone()
            }],
        )?;
        this.dm().call("persist", args![d])?;
        this.dm().call("flush", &[])?;

        d = this
            .dm()
            .call("find", args![get_class(args![d])?, d.get("id")?])?;
        d.get("coll")?.call("move", args![0, 1])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        d = this
            .dm()
            .call("find", args![get_class(args![d])?, d.get("id")?])?;
        assert_count(2, d.get("coll")?);
        assert_equals(&e2, d.get("coll")?.at(0)?);
        assert_equals(&e1, d.get("coll")?.at(1)?);
        Ok(())
    });
}

// @see ClassMetadata::CHANGETRACKING_NOTIFY
#[test]
fn testModifyingCollectionInChangeTrackingNotifyDocument() {
    run(
        &TEST,
        "testModifyingCollectionInChangeTrackingNotifyDocument",
        |this| {
            let repository = this.dm().call("getRepository", args![FILE])?;

            let f1 = repository.call(
                "uploadFromFile",
                args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")],
            )?;
            let f2 = repository.call(
                "uploadFromFile",
                args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")],
            )?;

            let mut profile = new(PROFILE_NOTIFY, &[])?;
            profile.call("getImages", &[])?.call("add", args![f1])?;
            profile.call("getImages", &[])?.call("add", args![f2])?;
            this.dm().call("persist", args![profile])?;
            this.dm().call("flush", &[])?;

            profile = this.dm().call(
                "find",
                args![
                    get_class(args![profile])?,
                    profile.call("getProfileId", &[])?
                ],
            )?;
            profile.call("getImages", &[])?.call("move", args![0, 1])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            profile = this.dm().call(
                "find",
                args![
                    get_class(args![profile])?,
                    profile.call("getProfileId", &[])?
                ],
            )?;
            assert_count(2, profile.call("getImages", &[])?);
            assert_equals(
                f2.call("getId", &[])?,
                profile.call("getImages", &[])?.at(0)?.call("getId", &[])?,
            );
            assert_equals(
                f1.call("getId", &[])?,
                profile.call("getImages", &[])?.at(1)?.call("getId", &[])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testMethodWithVoidReturnType() {
    run(&TEST, "testMethodWithVoidReturnType", |this| {
        let mut d = new(DOCUMENT_WITH_CUSTOM_COLLECTION, &[])?;
        this.dm().call("persist", args![d])?;
        this.dm().call("flush", &[])?;

        d = this
            .dm()
            .call("find", args![get_class(args![d])?, d.get("id")?])?;
        assert_instance_of(MY_EMBEDS_COLLECTION, d.get("coll")?);
        d.get("coll")?.call("nothingReally", &[])?;
        Ok(())
    });
}

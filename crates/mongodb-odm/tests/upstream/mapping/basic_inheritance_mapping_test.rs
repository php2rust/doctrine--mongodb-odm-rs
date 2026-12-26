//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/BasicInheritanceMappingTest.php

use crate::php::{test_case as base, *};

const CLASS_METADATA_FACTORY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactory";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const TRANSIENT_BASE_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\TransientBaseClass";
const DOCUMENT_SUB_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\DocumentSubClass";
const DOCUMENT_SUB_CLASS2: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\DocumentSubClass2";
const GRID_FS_CHILD_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\GridFSChildClass";
const MAPPED_SUPERCLASS_BASE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\MappedSuperclassBase";
const MAPPED_SUPERCLASS_RELATED1: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\MappedSuperclassRelated1";
const GRID_FS_PARENT_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\GridFSParentClass";

/// The classes of the file.
pub fn declare() {
    class(TRANSIENT_BASE_CLASS)
        .property(property("transient1").private())
        .property(property("transient2").private())
        .declare();
    class(DOCUMENT_SUB_CLASS)
        .extends(TRANSIENT_BASE_CLASS)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
    class(MAPPED_SUPERCLASS_BASE)
        .attribute("MappedSuperclass", named! {})
        .attribute(
            "ReadPreference",
            named! { value: "secondary", tags: array![array! { "dc" => "east" }] },
        )
        .property(
            property("mapped1")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("mapped2")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("mappedRelated1").private().attribute(
            "ReferenceOne",
            named! { targetDocument: MAPPED_SUPERCLASS_RELATED1 },
        ))
        .property(property("transient").private())
        .declare();
    class(MAPPED_SUPERCLASS_RELATED1)
        .attribute("Document", named! {})
        .property(
            property("id")
                .private()
                .attribute("Id", named! { strategy: "none" }),
        )
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
    class(DOCUMENT_SUB_CLASS2)
        .extends(MAPPED_SUPERCLASS_BASE)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
    class(GRID_FS_PARENT_CLASS)
        .attribute("File", named! { bucketName: "myFile", chunkSizeBytes: 112 })
        .attribute("DiscriminatorField", named! { value: "type" })
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
    class(GRID_FS_CHILD_CLASS)
        .extends(GRID_FS_PARENT_CLASS)
        .attribute("File", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\BasicInheritanceMappingTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    this.set("factory", new(CLASS_METADATA_FACTORY, &[])?)?;
    this.get("factory")?
        .call("setDocumentManager", args![this.dm()])?;
    this.get("factory")?.call(
        "setConfiguration",
        args![this.dm().call("getConfiguration", &[])?],
    )?;
    Ok(Value::Null)
}

#[test]
fn testGetMetadataForTransientClassThrowsException() {
    run(
        &TEST,
        "testGetMetadataForTransientClassThrowsException",
        |this| {
            expect_exception(MAPPING_EXCEPTION).thrown_by(|| {
                this.get("factory")?
                    .call("getMetadataFor", args![TRANSIENT_BASE_CLASS])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testGetMetadataForSubclassWithTransientBaseClass() {
    run(
        &TEST,
        "testGetMetadataForSubclassWithTransientBaseClass",
        |this| {
            let class_value = this
                .get("factory")?
                .call("getMetadataFor", args![DOCUMENT_SUB_CLASS])?;

            assert_empty(class_value.get("subClasses")?);
            assert_empty(class_value.get("parentClasses")?);
            assert_true(isset(|| Ok(class_value.get("fieldMappings")?.at("id")?)));
            assert_true(isset(|| {
                Ok(class_value.get("fieldMappings")?.at("name")?)
            }));
            Ok(())
        },
    );
}

#[test]
fn testGetMetadataForSubclassWithMappedSuperclass() {
    run(
        &TEST,
        "testGetMetadataForSubclassWithMappedSuperclass",
        |this| {
            let class_value = this
                .get("factory")?
                .call("getMetadataFor", args![DOCUMENT_SUB_CLASS2])?;

            assert_empty(class_value.get("subClasses")?);
            assert_empty(class_value.get("parentClasses")?);

            assert_true(isset(|| {
                Ok(class_value.get("fieldMappings")?.at("mapped1")?)
            }));
            assert_true(isset(|| {
                Ok(class_value.get("fieldMappings")?.at("mapped2")?)
            }));
            assert_true(isset(|| Ok(class_value.get("fieldMappings")?.at("id")?)));
            assert_true(isset(|| {
                Ok(class_value.get("fieldMappings")?.at("name")?)
            }));

            assert_false(isset(|| {
                Ok(class_value
                    .get("fieldMappings")?
                    .at("mapped1")?
                    .at("inherited")?)
            }));
            assert_false(isset(|| {
                Ok(class_value
                    .get("fieldMappings")?
                    .at("mapped2")?
                    .at("inherited")?)
            }));
            assert_false(isset(|| {
                Ok(class_value.get("fieldMappings")?.at("transient")?)
            }));

            assert_true(isset(|| {
                Ok(class_value.get("fieldMappings")?.at("mappedRelated1")?)
            }));
            Ok(())
        },
    );
}

#[test]
fn testSerializationWithPrivateFieldsFromMappedSuperclass() {
    run(
        &TEST,
        "testSerializationWithPrivateFieldsFromMappedSuperclass",
        |this| {
            let class_value = this
                .get("factory")?
                .call("getMetadataFor", args![DOCUMENT_SUB_CLASS2])?;

            let class2 = unserialize(args![serialize(args![class_value])?])?;

            assert_true(isset(|| {
                Ok(class2.get("propertyAccessors")?.at("mapped1")?)
            }));
            assert_true(isset(|| {
                Ok(class2.get("propertyAccessors")?.at("mapped2")?)
            }));
            assert_true(isset(|| {
                Ok(class2.get("propertyAccessors")?.at("mappedRelated1")?)
            }));
            Ok(())
        },
    );
}

#[test]
fn testReadPreferenceIsInherited() {
    run(&TEST, "testReadPreferenceIsInherited", |this| {
        let class_value = this
            .get("factory")?
            .call("getMetadataFor", args![DOCUMENT_SUB_CLASS2])?;

        assert_same("secondary", class_value.get("readPreference")?);
        assert_equals(
            array![array! { "dc" => "east" }],
            class_value.get("readPreferenceTags")?,
        );
        Ok(())
    });
}

#[test]
fn testGridFSOptionsAreInherited() {
    run(&TEST, "testGridFSOptionsAreInherited", |this| {
        let class_value = this
            .get("factory")?
            .call("getMetadataFor", args![GRID_FS_CHILD_CLASS])?;

        assert_true(class_value.get("isFile")?);
        assert_same(112, class_value.call("getChunkSizeBytes", &[])?);
        assert_same("myFile", class_value.call("getBucketName", &[])?);
        Ok(())
    });
}

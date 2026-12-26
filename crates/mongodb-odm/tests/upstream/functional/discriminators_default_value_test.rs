//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/DiscriminatorsDefaultValueTest.php

use crate::php::{test_case as base, *};

const CHILD_DOCUMENT_WITHOUT_DISCRIMINATOR: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildDocumentWithoutDiscriminator";
const PARENT_DOCUMENT_WITHOUT_DISCRIMINATOR: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ParentDocumentWithoutDiscriminator";
const CHILD_DOCUMENT_WITH_DISCRIMINATOR: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildDocumentWithDiscriminator";
const CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildDocumentWithDiscriminatorSimple";
const PARENT_DOCUMENT_WITH_DISCRIMINATOR: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ParentDocumentWithDiscriminator";
const CHILD_DOCUMENT_WITH_DISCRIMINATOR_COMPLEX: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildDocumentWithDiscriminatorComplex";
const PARENT_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ParentDocument";
const CHILD_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildDocument";

/// The classes of the file.
pub fn declare() {
    // Unmapped superclasses
    class(PARENT_DOCUMENT)
        .is_abstract()
        .attribute("Document", named! { collection: "discriminator_parent" })
        .property(property("id").protected().attribute("Id", named! {}))
        .property(property("referencedChild").protected())
        .property(property("referencedChildren").protected())
        .property(property("embeddedChild").protected())
        .property(property("embeddedChildren").protected())
        .method("__construct", |this, a| {
            let children = param(a, 0);
            this.set("referencedChild", children.at(0)?)?;
            this.set("referencedChildren", &children)?;
            this.set("embeddedChild", children.at(0)?)?;
            this.set("embeddedChildren", &children)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getReferencedChild", |this, _| this.get("referencedChild"))
        .method("getReferencedChildren", |this, _| {
            this.get("referencedChildren")
        })
        .method("getEmbeddedChild", |this, _| this.get("embeddedChild"))
        .method("getEmbeddedChildren", |this, _| {
            this.get("embeddedChildren")
        })
        .declare();
    class(CHILD_DOCUMENT)
        .is_abstract()
        .attribute("Document", named! { collection: "discriminator_child" })
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("type")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let type_value = param(a, 0);
            this.set("type", &type_value)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getType", |this, _| this.get("type"))
        .declare();

    // Documents without discriminators - used to create "legacy" data
    class(PARENT_DOCUMENT_WITHOUT_DISCRIMINATOR)
        .extends(PARENT_DOCUMENT)
        .attribute("Document", named! { collection: "discriminator_parent" })
        .property(property("referencedChild").protected().attribute(
            "ReferenceOne",
            named! { targetDocument: CHILD_DOCUMENT_WITHOUT_DISCRIMINATOR },
        ))
        .property(property("referencedChildren").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: CHILD_DOCUMENT_WITHOUT_DISCRIMINATOR },
        ))
        .property(property("embeddedChild").protected().attribute(
            "EmbedOne",
            named! { targetDocument: CHILD_DOCUMENT_WITHOUT_DISCRIMINATOR },
        ))
        .property(property("embeddedChildren").protected().attribute(
            "EmbedMany",
            named! { targetDocument: CHILD_DOCUMENT_WITHOUT_DISCRIMINATOR },
        ))
        .declare();
    class(CHILD_DOCUMENT_WITHOUT_DISCRIMINATOR)
        .extends(CHILD_DOCUMENT)
        .attribute("Document", named! { collection: "discriminator_child" })
        .declare();

    // Documents with discriminators - these represent a "refactored" document structure
    class(PARENT_DOCUMENT_WITH_DISCRIMINATOR)
        .extends(PARENT_DOCUMENT)
        .attribute("Document", named! { collection: "discriminator_parent" })
        .property(property("referencedChild").protected().attribute(
            "ReferenceOne",
            named! { targetDocument: CHILD_DOCUMENT_WITH_DISCRIMINATOR },
        ))
        .property(property("referencedChildren").protected().attribute(
            "ReferenceMany",
            named! { targetDocument: CHILD_DOCUMENT_WITH_DISCRIMINATOR },
        ))
        .property(property("embeddedChild").protected().attribute(
            "EmbedOne",
            named! { targetDocument: CHILD_DOCUMENT_WITH_DISCRIMINATOR },
        ))
        .property(property("embeddedChildren").protected().attribute(
            "EmbedMany",
            named! { targetDocument: CHILD_DOCUMENT_WITH_DISCRIMINATOR },
        ))
        .declare();
    class(CHILD_DOCUMENT_WITH_DISCRIMINATOR).extends(CHILD_DOCUMENT)
        .attribute("Document", named! { collection: "discriminator_child" })
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "discriminator" })
        .attribute("DiscriminatorMap", named! { value: array! { "simple" => CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE, "complex" => CHILD_DOCUMENT_WITH_DISCRIMINATOR_COMPLEX } })
        .attribute("DefaultDiscriminatorValue", named! { value: "simple" })
        .declare();
    class(CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE)
        .extends(CHILD_DOCUMENT_WITH_DISCRIMINATOR)
        .attribute("Document", named! { collection: "discriminator_child" })
        .declare();
    class(CHILD_DOCUMENT_WITH_DISCRIMINATOR_COMPLEX)
        .extends(CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE)
        .attribute("Document", named! { collection: "discriminator_child" })
        .property(
            property("value")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let type_value = param(a, 0);
            let value = param(a, 1);
            call_parent(
                CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE,
                this,
                "__construct",
                args![type_value],
            )?;

            this.set("value", &value)?;
            Ok(Value::Null)
        })
        .method("getValue", |this, _| this.get("value"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DiscriminatorsDefaultValueTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;
    Ok(Value::Null)
}

// This test demonstrates a document without discriminator being treated with defaultDiscriminatorValue
#[test]
fn testLoadDocumentWithDefaultValue() {
    run(&TEST, "testLoadDocumentWithDefaultValue", |this| {
        let mut first_child_without_discriminator = Value::Null;
        let mut second_child_without_discriminator = Value::Null;
        let mut parent_without_discriminator = Value::Null;

        // Create referenced document without discriminator value
        this.dm().call(
            "persist",
            args![{
                first_child_without_discriminator = new(
                    CHILD_DOCUMENT_WITHOUT_DISCRIMINATOR,
                    args!["firstWithoutDiscriminator"],
                )?;
                first_child_without_discriminator.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                second_child_without_discriminator = new(
                    CHILD_DOCUMENT_WITHOUT_DISCRIMINATOR,
                    args!["firstWithoutDiscriminator"],
                )?;
                second_child_without_discriminator.clone()
            }],
        )?;

        let children = array![
            first_child_without_discriminator,
            second_child_without_discriminator
        ];
        this.dm().call(
            "persist",
            args![{
                parent_without_discriminator =
                    new(PARENT_DOCUMENT_WITHOUT_DISCRIMINATOR, args![children])?;
                parent_without_discriminator.clone()
            }],
        )?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let child_with_discriminator = this.dm().call(
            "find",
            args![
                CHILD_DOCUMENT_WITH_DISCRIMINATOR,
                first_child_without_discriminator.call("getId", &[])?
            ],
        )?;
        assert_instance_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE,
            &child_with_discriminator,
        );
        assert_same(
            "firstWithoutDiscriminator",
            child_with_discriminator.call("getType", &[])?,
        );

        let parent_with_discriminator = this.dm().call(
            "find",
            args![
                PARENT_DOCUMENT_WITH_DISCRIMINATOR,
                parent_without_discriminator.call("getId", &[])?
            ],
        )?;
        assert_not_null(&parent_with_discriminator);
        assert_instance_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE,
            parent_with_discriminator.call("getReferencedChild", &[])?,
        );
        assert_instance_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE,
            parent_with_discriminator.call("getEmbeddedChild", &[])?,
        );
        assert_contains_only_instances_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE,
            parent_with_discriminator.call("getReferencedChildren", &[])?,
        );
        assert_contains_only_instances_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE,
            parent_with_discriminator.call("getEmbeddedChildren", &[])?,
        );
        Ok(())
    });
}

// This test ensures that a discriminatorValue is stored in the database and overrides the default
#[test]
fn testLoadDocumentWithDifferentChild() {
    run(&TEST, "testLoadDocumentWithDifferentChild", |this| {
        let mut first_child_with_discriminator = Value::Null;
        let mut second_child_with_discriminator = Value::Null;
        let mut parent_with_discriminator = Value::Null;
        this.dm().call(
            "persist",
            args![{
                first_child_with_discriminator = new(
                    CHILD_DOCUMENT_WITH_DISCRIMINATOR_COMPLEX,
                    args!["firstWithDiscriminator", "veryComplex"],
                )?;
                first_child_with_discriminator.clone()
            }],
        )?;
        this.dm().call(
            "persist",
            args![{
                second_child_with_discriminator = new(
                    CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE,
                    args!["secondWithDiscriminator"],
                )?;
                second_child_with_discriminator.clone()
            }],
        )?;

        let children = array![
            first_child_with_discriminator,
            second_child_with_discriminator
        ];
        this.dm().call(
            "persist",
            args![{
                parent_with_discriminator =
                    new(PARENT_DOCUMENT_WITH_DISCRIMINATOR, args![children])?;
                parent_with_discriminator.clone()
            }],
        )?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        parent_with_discriminator = this.dm().call(
            "find",
            args![
                PARENT_DOCUMENT_WITH_DISCRIMINATOR,
                parent_with_discriminator.call("getId", &[])?
            ],
        )?;
        assert_not_null(&parent_with_discriminator);
        assert_instance_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_COMPLEX,
            parent_with_discriminator.call("getReferencedChild", &[])?,
        );
        assert_instance_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_COMPLEX,
            parent_with_discriminator.call("getEmbeddedChild", &[])?,
        );

        // Check referenceMany mapping
        let mut referenced_children = parent_with_discriminator
            .call("getReferencedChildren", &[])?
            .call("toArray", &[])?;
        assert_instance_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_COMPLEX,
            referenced_children.at(0)?,
        );
        assert_same(
            "firstWithDiscriminator",
            referenced_children.at(0)?.call("getType", &[])?,
        );

        assert_instance_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE,
            referenced_children.at(1)?,
        );
        assert_same(
            "secondWithDiscriminator",
            referenced_children.at(1)?.call("getType", &[])?,
        );

        // Check embedMany mapping
        referenced_children = parent_with_discriminator
            .call("getEmbeddedChildren", &[])?
            .call("toArray", &[])?;
        assert_instance_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_COMPLEX,
            referenced_children.at(0)?,
        );
        assert_same(
            "firstWithDiscriminator",
            referenced_children.at(0)?.call("getType", &[])?,
        );

        assert_instance_of(
            CHILD_DOCUMENT_WITH_DISCRIMINATOR_SIMPLE,
            referenced_children.at(1)?,
        );
        assert_same(
            "secondWithDiscriminator",
            referenced_children.at(1)?.call("getType", &[])?,
        );
        Ok(())
    });
}

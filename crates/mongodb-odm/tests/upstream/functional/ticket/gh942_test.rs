//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH942Test.php

use crate::php::*;

const GH942_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH942Document";
const GH942_DOCUMENT_CLASSNAME: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH942Document";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const GH942_DOCUMENT_PARENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH942DocumentParent";
const GH942_DOCUMENT_CHILD: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH942DocumentChild";
const GH942_DOCUMENT_PARENT_CLASSNAME: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH942DocumentParent";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";

/// The classes of the file.
pub fn declare() {
    class(GH942_DOCUMENT)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH942_DOCUMENT_PARENT)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "p" => GH942_DOCUMENT_PARENT } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH942_DOCUMENT_CHILD)
        .extends(GH942_DOCUMENT_PARENT)
        .attribute("Document", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH942Test",
    ..TestClass::BASE
};

#[test]
fn testDiscriminatorValueUsesClassNameIfMapIsNotDefined() {
    run(
        &TEST,
        "testDiscriminatorValueUsesClassNameIfMapIsNotDefined",
        |this| {
            let mut doc = new(GH942_DOCUMENT, &[])?;
            doc.set("name", "foo")?;

            this.dm().call("persist", args![doc])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            doc = this
                .dm()
                .call("getDocumentCollection", args![GH942_DOCUMENT_CLASSNAME])?
                .call(
                    "findOne",
                    args![array! { "_id" => new(OBJECT_ID, args![doc.get("id")?])? }],
                )?;

            assert_same("foo", doc.at("name")?);
            assert_same(GH942_DOCUMENT_CLASSNAME, doc.at("type")?);
            Ok(())
        },
    );
}

#[test]
fn testDiscriminatorValueUsesClassNameIfNotInMap() {
    run(
        &TEST,
        "testDiscriminatorValueUsesClassNameIfNotInMap",
        |this| {
            let mut parent = new(GH942_DOCUMENT_PARENT, &[])?;
            parent.set("name", "parent")?;
            let child = new(GH942_DOCUMENT_CHILD, &[])?;
            child.set("name", "child")?;

            this.dm().call("persist", args![parent])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            parent = this
                .dm()
                .call(
                    "getDocumentCollection",
                    args![GH942_DOCUMENT_PARENT_CLASSNAME],
                )?
                .call(
                    "findOne",
                    args![array! { "_id" => new(OBJECT_ID, args![parent.get("id")?])? }],
                )?;

            assert_same("parent", parent.at("name")?);
            assert_same("p", parent.at("type")?);

            this.dm().call("persist", args![child])?;
            expect_exception(MAPPING_EXCEPTION)
                .message(format!(
                    "Document class \"{}\" is unlisted in the discriminator map.",
                    GH942_DOCUMENT_CHILD
                ))
                .thrown_by(|| {
                    this.dm().call("flush", &[])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/VersionTest.php

use crate::php::*;

const VERSIONED_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\VersionedDocument";
const VERSIONED_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\VersionedEmbeddedDocument";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(VERSIONED_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("version")
                .default(1)
                .attribute("Field", named! { r#type: "int", name: "_version" })
                .attribute("Version", named! {}),
        )
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("embedMany").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: VERSIONED_EMBEDDED_DOCUMENT },
        ))
        .method("__construct", |this, _| {
            this.set("embedMany", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(VERSIONED_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("value").attribute("Field", named! { r#type: "string" }))
        .property(property("embedMany").attribute(
            "EmbedMany",
            named! { targetDocument: VERSIONED_EMBEDDED_DOCUMENT },
        ))
        .method("__construct", |this, a| {
            let value = param(a, 0);
            this.set("value", &value)?;
            this.set("embedMany", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\VersionTest",
    ..TestClass::BASE
};

#[test]
fn testVersioningWhenManipulatingEmbedMany() {
    run(&TEST, "testVersioningWhenManipulatingEmbedMany", |this| {
        let mut expected_version = 1.to_value();
        let mut doc = new(VERSIONED_DOCUMENT, &[])?;
        doc.set("name", "test")?;
        doc.write(
            &[property_step("embedMany"), Step::Push],
            new(VERSIONED_EMBEDDED_DOCUMENT, args!["embed 1"])?,
        )?;
        doc.write(
            &[property_step("embedMany"), Step::Push],
            new(VERSIONED_EMBEDDED_DOCUMENT, args!["embed 2"])?,
        )?;
        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;
        assert_equals(
            {
                let old = expected_version.clone();
                expected_version = ops::add(&expected_version.clone(), &Value::Int(1))?;
                old
            },
            doc.get("version")?,
        );

        doc.write(
            &[property_step("embedMany"), Step::Push],
            new(VERSIONED_EMBEDDED_DOCUMENT, args!["embed 3"])?,
        )?;
        this.dm().call("flush", &[])?;
        assert_equals(
            {
                let old = expected_version.clone();
                expected_version = ops::add(&expected_version.clone(), &Value::Int(1))?;
                old
            },
            doc.get("version")?,
        );

        doc.write(
            &[
                property_step("embedMany"),
                at(0),
                property_step("embedMany"),
                Step::Push,
            ],
            new(VERSIONED_EMBEDDED_DOCUMENT, args!["deeply embed 1"])?,
        )?;
        this.dm().call("flush", &[])?;
        assert_equals(
            {
                let old = expected_version.clone();
                expected_version = ops::add(&expected_version.clone(), &Value::Int(1))?;
                old
            },
            doc.get("version")?,
        );

        doc.unset(&[property_step("embedMany"), at(1)])?;
        this.dm().call("flush", &[])?;
        assert_equals(
            {
                let old = expected_version.clone();
                expected_version = ops::add(&expected_version.clone(), &Value::Int(1))?;
                old
            },
            doc.get("version")?,
        );

        doc.get("embedMany")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        assert_equals(
            {
                let old = expected_version.clone();
                expected_version = ops::add(&expected_version.clone(), &Value::Int(1))?;
                old
            },
            doc.get("version")?,
        );

        doc.set("embedMany", Value::Null)?;
        this.dm().call("flush", &[])?;
        assert_equals(
            {
                let old = expected_version.clone();
                expected_version = ops::add(&expected_version.clone(), &Value::Int(1))?;
                old
            },
            doc.get("version")?,
        );
        Ok(())
    });
}

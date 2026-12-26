//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2789Test.php

use crate::php::*;

const REFLECTION_PROPERTY: &str = "ReflectionProperty";
const TYPE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Type";
const GH2789_CUSTOM_TYPE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2789CustomType";
const GH2789_VERSIONED_UUID: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2789VersionedUuid";
const BINARY: &str = "MongoDB\\BSON\\Binary";
const VERSIONABLE: &str = "Doctrine\\ODM\\MongoDB\\Types\\Versionable";

/// The classes of the file.
pub fn declare() {
    class(GH2789_VERSIONED_UUID)
        .attribute("Document", named! { collection: "gh2789_versioned_uuid" })
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property("version", "int")
                .attribute("Version", named! {})
                .attribute("Field", named! { r#type: GH2789_CUSTOM_TYPE }),
        )
        .property(
            typed_property("message", "string").attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let message = param(a, 0);
            this.set("message", &message)?;

            Ok(Value::Null)
        })
        .declare();

    // Custom type that stores an integer as a MongoDB Binary subtype 142.
    class(GH2789_CUSTOM_TYPE)
        .extends(TYPE)
        .implements(VERSIONABLE)
        .method("convertToPHPValue", |_, a| {
            let value = param(a, 0);

            Ok(Value::Int(ops::to_int(&value.call("getData", &[])?)))
        })
        .method("convertToDatabaseValue", |_, a| {
            let value = param(a, 0);

            new(BINARY, args![text(&value), 142])
        })
        .method("getNextVersion", |_, a| {
            let current_value = param(a, 0);
            if current_value.is_null() {
                return Ok(1.to_value());
            }

            ops::add(&current_value.clone(), &1.to_value())
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2789Test",
    ..TestClass::BASE
};

fn restoreTypeMap(_: &Case, _: &[Value]) -> R {
    let r_value = new(REFLECTION_PROPERTY, args![TYPE, "typesMap"])?;
    r_value.call(
        "setValue",
        args![Value::Null, r_value.call("getDefaultValue", &[])?],
    )?;
    Ok(Value::Null)
}

#[test]
fn testVersionWithCustomType() {
    run(&TEST, "testVersionWithCustomType", |this| {
        call_static(
            TYPE,
            "addType",
            args![GH2789_CUSTOM_TYPE, GH2789_CUSTOM_TYPE],
        )?;

        let doc = new(GH2789_VERSIONED_UUID, args!["original message"])?;

        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;

        let mut documents = this
            .dm()
            .call("getDocumentCollection", args![GH2789_VERSIONED_UUID])?
            .call("find", &[])?
            .call("toArray", &[])?;
        assert_count(1, &documents);
        assert_equals(
            new(BINARY, args!["1", 142])?,
            documents.at(0)?.at("version")?,
        );

        doc.set("message", "new message")?;
        this.dm().call("persist", args![doc])?;
        this.dm().call("flush", &[])?;

        documents = this
            .dm()
            .call("getDocumentCollection", args![GH2789_VERSIONED_UUID])?
            .call("find", &[])?
            .call("toArray", &[])?;
        assert_count(1, &documents);
        assert_equals(
            new(BINARY, args!["2", 142])?,
            documents.at(0)?.at("version")?,
        );
        Ok(())
    });
}

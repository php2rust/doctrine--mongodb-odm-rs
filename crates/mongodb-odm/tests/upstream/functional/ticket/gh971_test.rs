//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH971Test.php

use crate::php::*;

const CAR: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Car";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const BICYCLE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Bicycle";
const TANDEM: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Tandem";
const VEHICLE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Vehicle";

/// The classes of the file.
pub fn declare() {
    class(VEHICLE)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "SINGLE_COLLECTION" })
        .attribute("DiscriminatorField", named! { value: "type" })
        .attribute(
            "DiscriminatorMap",
            named! { value: array! { "car" => CAR, "bicycle" => BICYCLE, "tandem" => TANDEM } },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("features").attribute("EmbedMany", named! {}))
        .declare();
    class(CAR)
        .extends(VEHICLE)
        .attribute("Document", named! {})
        .declare();
    class(BICYCLE)
        .extends(VEHICLE)
        .attribute("Document", named! {})
        .declare();
    class(TANDEM)
        .extends(BICYCLE)
        .attribute("Document", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH971Test",
    ..TestClass::BASE
};

#[test]
fn testUpdateOfInheritedDocumentUsingFindAndUpdate() {
    run(
        &TEST,
        "testUpdateOfInheritedDocumentUsingFindAndUpdate",
        |this| {
            let name = "Ferrari".to_value();
            let features = array!["Super Engine", "Huge Wheels"];

            // first query, create Car with name "Ferrari"
            this.dm()
                .call("createQueryBuilder", args![CAR])?
                .call("findAndUpdate", &[])?
                .call("upsert", args![true])?
                .call("field", args!["name"])?
                .call("equals", args![name])?
                .call("sort", args!["_id", -1])?
                .call("field", args!["features"])?
                .call("push", args![features.at(0)?])?
                .call("getQuery", &[])?
                .call("execute", &[])?;

            // second query: update existing "Ferrari" with new feature
            this.dm()
                .call("createQueryBuilder", args![CAR])?
                .call("findAndUpdate", &[])?
                .call("upsert", args![true])?
                .call("field", args!["name"])?
                .call("equals", args![name])?
                .call("sort", args!["_id", -1])?
                .call("field", args!["features"])?
                .call("push", args![features.at(1)?])?
                .call("getQuery", &[])?
                .call("execute", &[])?;

            let results = this
                .dm()
                .call("getRepository", args![CAR])?
                .call("findAll", &[])?;
            assert_count(1, &results);
            Ok(())
        },
    );
}

#[test]
fn testUpsertThrowsExceptionWithIndecisiveDiscriminator() {
    run(
        &TEST,
        "testUpsertThrowsExceptionWithIndecisiveDiscriminator",
        |this| {
            expect_exception(INVALID_ARGUMENT_EXCEPTION).message(format!("Upsert query that is to be performed on discriminated document does not have single discriminator. Either not use base class or set 'type' field manually.")).thrown_by(|| {
                this.dm().call("createQueryBuilder", args![BICYCLE])?.call("findAndUpdate", &[])?.call("upsert", args![true])?.call("field", args!["name"])?.call("equals", args!["Cool"])?.call("field", args!["features"])?.call("push", args!["2 people"])?.call("getQuery", &[])?.call("execute", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testUpsertWillUseProvidedDiscriminator() {
    run(&TEST, "testUpsertWillUseProvidedDiscriminator", |this| {
        this.dm()
            .call("createQueryBuilder", args![BICYCLE])?
            .call("findAndUpdate", &[])?
            .call("upsert", args![true])?
            .call("field", args!["type"])?
            .call("equals", args!["tandem"])?
            .call("field", args!["name"])?
            .call("equals", args!["Cool"])?
            .call("field", args!["features"])?
            .call("push", args!["2 people"])?
            .call("getQuery", &[])?
            .call("execute", &[])?;

        let results = this
            .dm()
            .call("getRepository", args![TANDEM])?
            .call("findAll", &[])?;
        assert_count(1, &results);
        Ok(())
    });
}

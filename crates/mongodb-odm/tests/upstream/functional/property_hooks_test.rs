//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/PropertyHooksTest.php

use crate::php::{test_case as base, *};

const USER: &str = "Documents84\\PropertyHooks\\User";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const MAPPING_VIRTUAL_PROPERTY: &str = "Documents84\\PropertyHooks\\MappingVirtualProperty";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\PropertyHooksTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    if this
        .dm()
        .call("getConfiguration", &[])?
        .call("isNativeLazyObjectEnabled", &[])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }

    base::markTestSkipped(
        this,
        args!["Property hooks require native lazy objects to be enabled."],
    )?;
    Ok(Value::Null)
}

#[test]
fn testMapPropertyHooks() {
    run(&TEST, "testMapPropertyHooks", |this| {
        let mut user = new(USER, &[])?;
        user.set("fullName", "John Doe")?;
        user.set("language", "EN")?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this.dm().call("find", args![USER, user.get("id")?])?;

        assert_same("John", user.get("first")?);
        assert_same("Doe", user.get("last")?);
        assert_same("John Doe", user.get("fullName")?);
        assert_same("EN", user.get("language")?);

        let document = this
            .dm()
            .call("createQueryBuilder", &[])?
            .call("find", args![USER])?
            .call("field", args!["id"])?
            .call("equals", args![user.get("id")?])?
            .call("select", args!["language"])?
            .call("hydrate", args![false])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_same("en", document.at("language")?);

        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "language" => "EN" }])?;

        assert_null(&user);

        user = this
            .dm()
            .call("getRepository", args![USER])?
            .call("findOneBy", args![array! { "language" => "en" }])?;

        assert_not_null(&user);
        Ok(())
    });
}

#[test]
fn testTriggerLazyLoadingWhenAccessingPropertyHooks() {
    run(
        &TEST,
        "testTriggerLazyLoadingWhenAccessingPropertyHooks",
        |this| {
            let mut user = new(USER, &[])?;
            user.set("fullName", "Ludwig von Beethoven")?;
            user.set("language", "DE")?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getReference", args![USER, user.get("id")?])?;

            assert_true(
                this.dm()
                    .call("getUnitOfWork", &[])?
                    .call("isUninitializedObject", args![user])?,
            );

            assert_same("Ludwig", user.get("first")?);
            assert_same("von Beethoven", user.get("last")?);
            assert_same("Ludwig von Beethoven", user.get("fullName")?);
            assert_same("DE", user.get("language")?);

            assert_false(
                this.dm()
                    .call("getUnitOfWork", &[])?
                    .call("isUninitializedObject", args![user])?,
            );

            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("getReference", args![USER, user.get("id")?])?;

            assert_same("Ludwig von Beethoven", user.get("fullName")?);
            Ok(())
        },
    );
}

#[test]
fn testMappingVirtualPropertyIsNotSupported() {
    run(&TEST, "testMappingVirtualPropertyIsNotSupported", |this| {
        expect_exception(MAPPING_EXCEPTION).message(r#"Mapping virtual property "fullName" on document "Documents84\PropertyHooks\MappingVirtualProperty" is not allowed."#).thrown_by(|| {
this.dm().call("getClassMetadata", args![MAPPING_VIRTUAL_PROPERTY])?;
Ok(())
})?;
        Ok(())
    });
}

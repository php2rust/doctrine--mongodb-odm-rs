//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/OrphanRemovalEmbedTest.php

use crate::php::*;

const ORPHAN_REMOVAL_CASCADE_PROFILE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\OrphanRemovalCascadeProfile";
const ORPHAN_REMOVAL_CASCADE_ADDRESS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\OrphanRemovalCascadeAddress";
const ORPHAN_REMOVAL_CASCADE_USER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\OrphanRemovalCascadeUser";

/// The classes of the file.
pub fn declare() {
    class(ORPHAN_REMOVAL_CASCADE_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("profile").attribute(
            "EmbedOne",
            named! { targetDocument: ORPHAN_REMOVAL_CASCADE_PROFILE },
        ))
        .property(property("profileMany").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: ORPHAN_REMOVAL_CASCADE_PROFILE },
        ))
        .declare();
    class(ORPHAN_REMOVAL_CASCADE_PROFILE)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .property(property("address")
            .attribute("ReferenceOne", named! { targetDocument: ORPHAN_REMOVAL_CASCADE_ADDRESS, orphanRemoval: true, cascade: array!["all"] }))
        .property(property("addressMany")
            .attribute("ReferenceMany", named! { targetDocument: ORPHAN_REMOVAL_CASCADE_ADDRESS, orphanRemoval: true, cascade: array!["all"] }))
        .declare();
    class(ORPHAN_REMOVAL_CASCADE_ADDRESS)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\OrphanRemovalEmbedTest",
    ..TestClass::BASE
};

// Test unsetting an embedOne relationship
#[test]
fn testUnsettingEmbedOne() {
    run(&TEST, "testUnsettingEmbedOne", |this| {
        let profile = new(ORPHAN_REMOVAL_CASCADE_PROFILE, &[])?;
        let address = new(ORPHAN_REMOVAL_CASCADE_ADDRESS, &[])?;
        let user = new(ORPHAN_REMOVAL_CASCADE_USER, &[])?;
        profile.set("address", &address)?;
        user.set("profile", &profile)?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.set("profile", Value::Null)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_null(getAddressRepository(this, &[])?.call("find", args![address.get("id")?])?);
        Ok(())
    });
}

// Test Collection::remove() method on an embedMany relationship
#[test]
fn testRemoveEmbedMany() {
    run(&TEST, "testRemoveEmbedMany", |this| {
        let profile1 = new(ORPHAN_REMOVAL_CASCADE_PROFILE, &[])?;
        let address1 = new(ORPHAN_REMOVAL_CASCADE_ADDRESS, &[])?;
        profile1.set("address", &address1)?;

        let profile2 = new(ORPHAN_REMOVAL_CASCADE_PROFILE, &[])?;
        let address2 = new(ORPHAN_REMOVAL_CASCADE_ADDRESS, &[])?;
        profile2.set("address", &address2)?;

        let mut user = new(ORPHAN_REMOVAL_CASCADE_USER, &[])?;
        user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
        user.write(&[property_step("profileMany"), Step::Push], &profile2)?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        assert_not_null(getAddressRepository(this, &[])?.call("find", args![address1.get("id")?])?);
        assert_not_null(getAddressRepository(this, &[])?.call("find", args![address2.get("id")?])?);

        user.get("profileMany")?
            .call("removeElement", args![profile1])?;

        this.dm().call("flush", &[])?;

        user = getUserRepository(this, &[])?.call("find", args![user.get("id")?])?;
        assert_not_null(&user);
        assert_false(user.get("profileMany")?.call("contains", args![profile1])?);
        assert_null(getAddressRepository(this, &[])?.call("find", args![address1.get("id")?])?);
        assert_true(user.get("profileMany")?.call("contains", args![profile2])?);
        assert_not_null(getAddressRepository(this, &[])?.call("find", args![address2.get("id")?])?);
        Ok(())
    });
}

// Test Collection::clear() method on an embedMany relationship
#[test]
fn testClearEmbedMany() {
    run(&TEST, "testClearEmbedMany", |this| {
        let profile1 = new(ORPHAN_REMOVAL_CASCADE_PROFILE, &[])?;
        let address1 = new(ORPHAN_REMOVAL_CASCADE_ADDRESS, &[])?;
        profile1.set("address", &address1)?;

        let profile2 = new(ORPHAN_REMOVAL_CASCADE_PROFILE, &[])?;
        let address2 = new(ORPHAN_REMOVAL_CASCADE_ADDRESS, &[])?;
        profile2.set("address", &address2)?;

        let mut user = new(ORPHAN_REMOVAL_CASCADE_USER, &[])?;
        user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
        user.write(&[property_step("profileMany"), Step::Push], &profile2)?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.get("profileMany")?.call("clear", &[])?;

        this.dm().call("flush", &[])?;
        this.dm().call("detach", args![user])?;

        assert_null(getAddressRepository(this, &[])?.call("find", args![address1.get("id")?])?);
        assert_null(getAddressRepository(this, &[])?.call("find", args![address2.get("id")?])?);
        Ok(())
    });
}

// Test clearing and adding on an embedMany relationship
#[test]
fn testClearAndAddEmbedMany() {
    run(&TEST, "testClearAndAddEmbedMany", |this| {
        let profile1 = new(ORPHAN_REMOVAL_CASCADE_PROFILE, &[])?;
        let address1 = new(ORPHAN_REMOVAL_CASCADE_ADDRESS, &[])?;
        profile1.set("address", &address1)?;

        let profile2 = new(ORPHAN_REMOVAL_CASCADE_PROFILE, &[])?;
        let address2 = new(ORPHAN_REMOVAL_CASCADE_ADDRESS, &[])?;
        profile2.set("address", &address2)?;

        let profile3 = new(ORPHAN_REMOVAL_CASCADE_PROFILE, &[])?;
        let address3 = new(ORPHAN_REMOVAL_CASCADE_ADDRESS, &[])?;
        profile3.set("address", &address3)?;

        let mut user = new(ORPHAN_REMOVAL_CASCADE_USER, &[])?;
        user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
        user.write(&[property_step("profileMany"), Step::Push], &profile2)?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        user.get("profileMany")?.call("clear", &[])?;
        user.get("profileMany")?.call("add", args![profile3])?;

        this.dm().call("flush", &[])?;

        user = getUserRepository(this, &[])?.call("find", args![user.get("id")?])?;
        assert_not_null(&user);
        assert_false(user.get("profileMany")?.call("contains", args![profile1])?);
        assert_null(getAddressRepository(this, &[])?.call("find", args![address1.get("id")?])?);
        assert_false(user.get("profileMany")?.call("contains", args![profile2])?);
        assert_null(getAddressRepository(this, &[])?.call("find", args![address2.get("id")?])?);
        assert_true(user.get("profileMany")?.call("contains", args![profile3])?);
        assert_not_null(getAddressRepository(this, &[])?.call("find", args![address3.get("id")?])?);
        Ok(())
    });
}

fn getUserRepository(this: &Case, _: &[Value]) -> R {
    let repository = this
        .dm()
        .call("getRepository", args![ORPHAN_REMOVAL_CASCADE_USER])?;

    Ok(repository.clone())
}

fn getAddressRepository(this: &Case, _: &[Value]) -> R {
    let repository = this
        .dm()
        .call("getRepository", args![ORPHAN_REMOVAL_CASCADE_ADDRESS])?;

    Ok(repository.clone())
}

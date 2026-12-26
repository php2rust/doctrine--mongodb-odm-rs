//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/OrphanRemovalTest.php

use crate::php::*;

const ORPHAN_REMOVAL_PROFILE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\OrphanRemovalProfile";
const ORPHAN_REMOVAL_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\OrphanRemovalUser";

/// The classes of the file.
pub fn declare() {
    class(ORPHAN_REMOVAL_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("profile").attribute(
            "ReferenceOne",
            named! { targetDocument: ORPHAN_REMOVAL_PROFILE, orphanRemoval: true },
        ))
        .property(property("profileNoOrphanRemoval").attribute(
            "ReferenceOne",
            named! { targetDocument: ORPHAN_REMOVAL_PROFILE, orphanRemoval: false },
        ))
        .property(property("profileMany").default(array![]).attribute(
            "ReferenceMany",
            named! { targetDocument: ORPHAN_REMOVAL_PROFILE, orphanRemoval: true },
        ))
        .property(
            property("profileManyNoOrphanRemoval")
                .default(array![])
                .attribute(
                    "ReferenceMany",
                    named! { targetDocument: ORPHAN_REMOVAL_PROFILE, orphanRemoval: false },
                ),
        )
        .declare();
    class(ORPHAN_REMOVAL_PROFILE)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\OrphanRemovalTest",
    ..TestClass::BASE
};

#[test]
fn testOrphanRemoval() {
    run(&TEST, "testOrphanRemoval", |this| {
        let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
        let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
        user.set("profile", &profile1)?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![user.get("profile")?])?;
        this.dm().call("flush", &[])?;

        let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
        user.set("profile", &profile2)?;
        this.dm().call("persist", args![user.get("profile")?])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);

        user = getUserRepository(this, &[])?.call("find", args![user.get("id")?])?;
        user.set("profile", Value::Null)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_null(getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?);
        Ok(())
    });
}

#[test]
fn testNoOrphanRemoval() {
    run(&TEST, "testNoOrphanRemoval", |this| {
        let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
        let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
        user.set("profileNoOrphanRemoval", &profile1)?;
        this.dm().call("persist", args![user])?;
        this.dm()
            .call("persist", args![user.get("profileNoOrphanRemoval")?])?;
        this.dm().call("flush", &[])?;

        let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
        user.set("profileNoOrphanRemoval", &profile2)?;
        this.dm()
            .call("persist", args![user.get("profileNoOrphanRemoval")?])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_not_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);

        user = getUserRepository(this, &[])?.call("find", args![user.get("id")?])?;
        user.set("profileNoOrphanRemoval", Value::Null)?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_not_null(getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?);
        Ok(())
    });
}

#[test]
fn testOrphanRemovalOnReferenceMany() {
    run(&TEST, "testOrphanRemovalOnReferenceMany", |this| {
        let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
        let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;

        let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
        user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
        user.write(&[property_step("profileMany"), Step::Push], &profile2)?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![profile1])?;
        this.dm().call("persist", args![profile2])?;
        this.dm().call("flush", &[])?;

        user.get("profileMany")?
            .call("removeElement", args![profile1])?;
        this.dm().call("flush", &[])?;

        assert_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);
        assert_not_null(getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?);
        Ok(())
    });
}

#[test]
fn testNoOrphanRemovalOnReferenceMany() {
    run(&TEST, "testNoOrphanRemovalOnReferenceMany", |this| {
        let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
        let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;

        let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
        user.write(
            &[property_step("profileManyNoOrphanRemoval"), Step::Push],
            &profile1,
        )?;
        user.write(
            &[property_step("profileManyNoOrphanRemoval"), Step::Push],
            &profile2,
        )?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![profile1])?;
        this.dm().call("persist", args![profile2])?;
        this.dm().call("flush", &[])?;

        user.get("profileManyNoOrphanRemoval")?
            .call("removeElement", args![profile1])?;
        this.dm().call("flush", &[])?;

        assert_not_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);
        assert_not_null(getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?);
        Ok(())
    });
}

#[test]
fn testOrphanRemovalOnReferenceManyUsingClear() {
    run(
        &TEST,
        "testOrphanRemovalOnReferenceManyUsingClear",
        |this| {
            let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
            let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;

            let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
            user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
            user.write(&[property_step("profileMany"), Step::Push], &profile2)?;
            this.dm().call("persist", args![user])?;
            this.dm().call("persist", args![profile1])?;
            this.dm().call("persist", args![profile2])?;
            this.dm().call("flush", &[])?;

            user.get("profileMany")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            assert_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);
            assert_null(getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?);
            Ok(())
        },
    );
}

#[test]
fn testOrphanRemovalOnReferenceManyUsingClearUninitialized() {
    run(
        &TEST,
        "testOrphanRemovalOnReferenceManyUsingClearUninitialized",
        |this| {
            let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
            let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;

            let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
            user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
            user.write(&[property_step("profileMany"), Step::Push], &profile2)?;
            this.dm().call("persist", args![user])?;
            this.dm().call("persist", args![profile1])?;
            this.dm().call("persist", args![profile2])?;
            this.dm().call("flush", &[])?;

            // Ensure profileMany is uninitialized
            this.dm().call("detach", args![user])?;
            user = getUserRepository(this, &[])?.call("find", args![user.get("id")?])?;

            user.get("profileMany")?.call("clear", &[])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            assert_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);
            assert_null(getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?);
            Ok(())
        },
    );
}

#[test]
fn testOrphanRemovalOnReferenceManyUsingClearAndAddingNewElements() {
    run(
        &TEST,
        "testOrphanRemovalOnReferenceManyUsingClearAndAddingNewElements",
        |this| {
            let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
            let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
            let profile3 = new(ORPHAN_REMOVAL_PROFILE, &[])?;

            let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
            user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
            user.write(&[property_step("profileMany"), Step::Push], &profile2)?;
            this.dm().call("persist", args![user])?;
            this.dm().call("persist", args![profile1])?;
            this.dm().call("persist", args![profile2])?;
            this.dm().call("persist", args![profile3])?;
            this.dm().call("flush", &[])?;

            user.get("profileMany")?.call("clear", &[])?;
            user.get("profileMany")?.call("add", args![profile3])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            assert_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);
            assert_null(getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?);
            assert_not_null(
                getProfileRepository(this, &[])?.call("find", args![profile3.get("id")?])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testOrphanRemovalOnReferenceManyRemovingAndAddingNewElements() {
    run(
        &TEST,
        "testOrphanRemovalOnReferenceManyRemovingAndAddingNewElements",
        |this| {
            let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
            let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
            let profile3 = new(ORPHAN_REMOVAL_PROFILE, &[])?;

            let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
            user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
            user.write(&[property_step("profileMany"), Step::Push], &profile2)?;
            this.dm().call("persist", args![user])?;
            this.dm().call("persist", args![profile1])?;
            this.dm().call("persist", args![profile2])?;
            this.dm().call("persist", args![profile3])?;
            this.dm().call("flush", &[])?;

            user.get("profileMany")?
                .call("removeElement", args![profile1])?;
            user.get("profileMany")?.call("add", args![profile3])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            assert_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);
            assert_not_null(
                getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?,
            );
            assert_not_null(
                getProfileRepository(this, &[])?.call("find", args![profile3.get("id")?])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testOrphanRemovalOnReferenceManyUsingSet() {
    run(&TEST, "testOrphanRemovalOnReferenceManyUsingSet", |this| {
        let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
        let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
        let profile3 = new(ORPHAN_REMOVAL_PROFILE, &[])?;

        let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
        user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
        user.write(&[property_step("profileMany"), Step::Push], &profile2)?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![profile1])?;
        this.dm().call("persist", args![profile2])?;
        this.dm().call("persist", args![profile3])?;
        this.dm().call("flush", &[])?;

        user.get("profileMany")?.call("set", args![0, profile3])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        assert_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);
        assert_not_null(getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?);
        assert_not_null(getProfileRepository(this, &[])?.call("find", args![profile3.get("id")?])?);
        Ok(())
    });
}

#[test]
fn testOrphanRemovalWhenRemovingAndAddingSameElement() {
    run(
        &TEST,
        "testOrphanRemovalWhenRemovingAndAddingSameElement",
        |this| {
            let profile = new(ORPHAN_REMOVAL_PROFILE, &[])?;

            let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
            user.write(&[property_step("profileMany"), Step::Push], &profile)?;
            this.dm().call("persist", args![user])?;
            this.dm().call("persist", args![profile])?;
            this.dm().call("flush", &[])?;

            user.get("profileMany")?
                .call("removeElement", args![profile])?;
            user.get("profileMany")?.call("add", args![profile])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            assert_not_null(
                getProfileRepository(this, &[])?.call("find", args![profile.get("id")?])?,
            );
            Ok(())
        },
    );
}

#[test]
fn testOrphanRemovalOnRemoveWithoutCascade() {
    run(&TEST, "testOrphanRemovalOnRemoveWithoutCascade", |this| {
        let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
        let user = new(ORPHAN_REMOVAL_USER, &[])?;
        user.set("profile", &profile1)?;
        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![user.get("profile")?])?;
        this.dm().call("flush", &[])?;

        this.dm().call("remove", args![user])?;
        this.dm().call("flush", &[])?;

        assert_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);
        Ok(())
    });
}

#[test]
fn testOrphanRemovalReferenceManyOnRemoveWithoutCascade() {
    run(
        &TEST,
        "testOrphanRemovalReferenceManyOnRemoveWithoutCascade",
        |this| {
            let profile1 = new(ORPHAN_REMOVAL_PROFILE, &[])?;
            let profile2 = new(ORPHAN_REMOVAL_PROFILE, &[])?;

            let mut user = new(ORPHAN_REMOVAL_USER, &[])?;
            user.write(&[property_step("profileMany"), Step::Push], &profile1)?;
            user.write(&[property_step("profileMany"), Step::Push], &profile2)?;
            this.dm().call("persist", args![user])?;
            this.dm().call("persist", args![profile1])?;
            this.dm().call("persist", args![profile2])?;
            this.dm().call("flush", &[])?;

            this.dm().call("remove", args![user])?;
            this.dm().call("flush", &[])?;

            assert_null(getProfileRepository(this, &[])?.call("find", args![profile1.get("id")?])?);
            assert_null(getProfileRepository(this, &[])?.call("find", args![profile2.get("id")?])?);
            Ok(())
        },
    );
}

fn getUserRepository(this: &Case, _: &[Value]) -> R {
    let repository = this
        .dm()
        .call("getRepository", args![ORPHAN_REMOVAL_USER])?;

    Ok(repository.clone())
}

fn getProfileRepository(this: &Case, _: &[Value]) -> R {
    let repository = this
        .dm()
        .call("getRepository", args![ORPHAN_REMOVAL_PROFILE])?;

    Ok(repository.clone())
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Events/LifecycleCallbacksTest.php

use crate::php::*;

const USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\User";
const PROFILE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\Profile";
const DATE_TIME: &str = "DateTime";
const UNIT_OF_WORK_STATE_MANAGED: i64 = 1;
const CUSTOMER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\Customer";
const CART: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\Cart";
const BASE_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Events\\BaseDocument";

/// The classes of the file.
pub fn declare() {
    class(BASE_DOCUMENT)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("createdAt").attribute("Field", named! { r#type: "date" }))
        .property(property("updatedAt").attribute("Field", named! { r#type: "date" }))
        .property(property("prePersist").default(false))
        .property(property("postPersist").default(false))
        .property(property("preUpdate").default(false))
        .property(property("postUpdate").default(false))
        .property(property("preRemove").default(false))
        .property(property("postRemove").default(false))
        .property(property("preLoad").default(false))
        .property(property("postLoad").default(false))
        .property(property("preFlush").default(false))
        .method("prePersist", |this, a| {
            let e = param(a, 0);
            this.set("prePersist", true)?;
            this.set("createdAt", new(DATE_TIME, &[])?)?;
            Ok(Value::Null)
        })
        .method_attribute("prePersist", "PrePersist", named! {})
        .method("postPersist", |this, a| {
            let e = param(a, 0);
            this.set("postPersist", true)?;
            Ok(Value::Null)
        })
        .method_attribute("postPersist", "PostPersist", named! {})
        .method("preUpdate", |this, a| {
            let e = param(a, 0);
            this.set("preUpdate", true)?;
            this.set("updatedAt", new(DATE_TIME, &[])?)?;
            Ok(Value::Null)
        })
        .method_attribute("preUpdate", "PreUpdate", named! {})
        .method("postUpdate", |this, a| {
            let e = param(a, 0);
            this.set("postUpdate", true)?;
            Ok(Value::Null)
        })
        .method_attribute("postUpdate", "PostUpdate", named! {})
        .method("preRemove", |this, a| {
            let e = param(a, 0);
            this.set("preRemove", true)?;
            Ok(Value::Null)
        })
        .method_attribute("preRemove", "PreRemove", named! {})
        .method("postRemove", |this, a| {
            let e = param(a, 0);
            this.set("postRemove", true)?;
            Ok(Value::Null)
        })
        .method_attribute("postRemove", "PostRemove", named! {})
        .method("preLoad", |this, a| {
            let e = param(a, 0);
            this.set("preLoad", true)?;
            Ok(Value::Null)
        })
        .method_attribute("preLoad", "PreLoad", named! {})
        .method("postLoad", |this, a| {
            let e = param(a, 0);
            this.set("postLoad", true)?;
            Ok(Value::Null)
        })
        .method_attribute("postLoad", "PostLoad", named! {})
        .method("preFlush", |this, a| {
            let e = param(a, 0);
            this.set("preFlush", true)?;
            Ok(Value::Null)
        })
        .method_attribute("preFlush", "PreFlush", named! {})
        .declare();
    class(USER)
        .extends(BASE_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("profile").attribute("EmbedOne", named! { targetDocument: PROFILE }))
        .property(
            property("profiles")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: PROFILE }),
        )
        .property(
            property("friends")
                .default(array![])
                .attribute("ReferenceMany", named! { targetDocument: USER }),
        )
        .declare();
    class(CART)
        .extends(BASE_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("customer").attribute(
            "ReferenceOne",
            named! { targetDocument: CUSTOMER, inversedBy: "cart" },
        ))
        .declare();
    class(CUSTOMER)
        .extends(BASE_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("cart").attribute(
            "ReferenceOne",
            named! { targetDocument: CART, mappedBy: "customer" },
        ))
        .declare();
    class(PROFILE)
        .extends(BASE_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("profile").attribute("EmbedOne", named! { targetDocument: PROFILE }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Events\\LifecycleCallbacksTest",
    ..TestClass::BASE
};

fn createUser(this: &Case, a: &[Value]) -> R {
    let name = param_or(a, 0, "jon");
    let full_name = param_or(a, 1, "Jonathan H. Wage");
    let user = new(USER, &[])?;
    user.set("name", &name)?;
    user.set("profile", new(PROFILE, &[])?)?;
    user.get("profile")?.set("name", &full_name)?;
    this.dm().call("persist", args![user])?;
    this.dm().call("flush", &[])?;

    Ok(user.clone())
}

#[test]
fn testPreUpdateChangingValue() {
    run(&TEST, "testPreUpdateChangingValue", |this| {
        let mut user = createUser(this, &[])?;
        this.dm().call("clear", &[])?;

        user = this.dm().call("find", args![USER, user.get("id")?])?;
        assert_instance_of(DATE_TIME, user.get("createdAt")?);
        assert_instance_of(DATE_TIME, user.get("profile")?.get("createdAt")?);

        user.set("name", "jon changed")?;
        user.get("profile")?.set("name", "changed")?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this.dm().call("find", args![USER, user.get("id")?])?;
        assert_instance_of(DATE_TIME, user.get("updatedAt")?);
        assert_instance_of(DATE_TIME, user.get("profile")?.get("updatedAt")?);
        Ok(())
    });
}

#[test]
fn testPreAndPostPersist() {
    run(&TEST, "testPreAndPostPersist", |this| {
        let user = createUser(this, &[])?;
        assert_true(user.get("prePersist")?);
        assert_true(user.get("profile")?.get("prePersist")?);

        assert_true(user.get("postPersist")?);
        assert_true(user.get("profile")?.get("postPersist")?);
        Ok(())
    });
}

#[test]
fn testPreUpdate() {
    run(&TEST, "testPreUpdate", |this| {
        let user = createUser(this, &[])?;
        user.set("name", "jwage")?;
        user.get("profile")?.set("name", "Jon Doe")?;
        this.dm().call("flush", &[])?;

        assert_true(user.get("preUpdate")?);
        assert_true(user.get("profile")?.get("preUpdate")?);

        assert_true(user.get("postUpdate")?);
        assert_true(user.get("profile")?.get("postUpdate")?);
        Ok(())
    });
}

#[test]
fn testPreFlush() {
    run(&TEST, "testPreFlush", |this| {
        let user = createUser(this, &[])?;
        user.set("name", "jwage")?;
        user.get("profile")?.set("name", "Jon Doe")?;
        this.dm().call("flush", &[])?;

        assert_true(user.get("preFlush")?);
        assert_true(user.get("profile")?.get("preFlush")?);
        Ok(())
    });
}

#[test]
fn testPreLoadAndPostLoad() {
    run(&TEST, "testPreLoadAndPostLoad", |this| {
        let mut user = createUser(this, &[])?;
        this.dm().call("clear", &[])?;

        user = this.dm().call("find", args![USER, user.get("id")?])?;

        assert_true(user.get("preLoad")?);
        assert_true(user.get("profile")?.get("preLoad")?);
        assert_true(user.get("postLoad")?);
        assert_true(user.get("profile")?.get("postLoad")?);
        Ok(())
    });
}

#[test]
fn testPreAndPostRemove() {
    run(&TEST, "testPreAndPostRemove", |this| {
        let user = createUser(this, &[])?;

        assert_true(this.uow().call("isInIdentityMap", args![user])?);
        assert_true(
            this.uow()
                .call("isInIdentityMap", args![user.get("profile")?])?,
        );

        this.dm().call("remove", args![user])?;
        this.dm().call("flush", &[])?;

        assert_true(user.get("preRemove")?);
        assert_true(user.get("profile")?.get("preRemove")?);

        assert_true(user.get("postRemove")?);
        assert_true(user.get("profile")?.get("postRemove")?);
        Ok(())
    });
}

#[test]
fn testEmbedManyEvent() {
    run(&TEST, "testEmbedManyEvent", |this| {
        let mut user = new(USER, &[])?;
        user.set("name", "jon")?;
        let mut profile = new(PROFILE, &[])?;
        profile.set("name", "testing cool ya")?;
        user.write(&[property_step("profiles"), Step::Push], &profile)?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;

        assert_true(profile.get("prePersist")?);
        assert_true(profile.get("postPersist")?);
        assert_false(profile.get("preUpdate")?);
        assert_false(profile.get("postUpdate")?);

        profile.set("name", "changed")?;
        this.dm().call("flush", &[])?;

        assert_true(profile.get("preUpdate")?);
        assert_true(profile.get("postUpdate")?);

        this.dm().call("clear", &[])?;
        user = this.dm().call("find", args![USER, user.get("id")?])?;
        profile = user.get("profiles")?.at(0)?;

        assert_true(profile.get("preLoad")?);
        assert_true(profile.get("postLoad")?);

        profile.set("name", "w00t")?;
        this.dm().call("flush", &[])?;

        assert_true(user.get("preUpdate")?);
        assert_true(user.get("postUpdate")?);
        assert_true(profile.get("preUpdate")?);
        assert_true(profile.get("postUpdate")?);

        this.dm().call("remove", args![user])?;
        this.dm().call("flush", &[])?;

        assert_true(user.get("preRemove")?);
        assert_true(user.get("postRemove")?);
        assert_true(profile.get("preRemove")?);
        assert_true(profile.get("postRemove")?);
        Ok(())
    });
}

#[test]
fn testMultipleLevelsOfEmbedded() {
    run(&TEST, "testMultipleLevelsOfEmbedded", |this| {
        let mut user = createUser(this, &[])?;
        let mut profile = new(PROFILE, &[])?;
        profile.set("name", "2nd level")?;
        user.get("profile")?.set("profile", &profile)?;
        this.dm().call("flush", &[])?;

        assert_equals(
            UNIT_OF_WORK_STATE_MANAGED,
            this.uow().call(
                "getDocumentState",
                args![user.get("profile")?.get("profile")?],
            )?,
        );
        assert_true(this.uow().call(
            "isInIdentityMap",
            args![user.get("profile")?.get("profile")?],
        )?);

        assert_true(profile.get("prePersist")?);
        assert_true(profile.get("postPersist")?);
        assert_false(profile.get("preUpdate")?);
        assert_false(profile.get("postUpdate")?);

        profile.set("name", "2nd level changed")?;
        this.dm().call("flush", &[])?;

        assert_true(profile.get("preUpdate")?);
        assert_true(profile.get("postUpdate")?);

        this.dm().call("clear", &[])?;
        user = this.dm().call("find", args![USER, user.get("id")?])?;
        profile = user.get("profile")?.get("profile")?;
        profile.set("name", "2nd level changed again")?;

        let profile2 = new(PROFILE, &[])?;
        profile2.set("name", "test")?;
        user.write(&[property_step("profiles"), Step::Push], &profile2)?;
        this.dm().call("flush", &[])?;

        assert_false(profile.get("prePersist")?);
        assert_false(profile.get("postPersist")?);
        assert_true(profile.get("preUpdate")?);
        assert_true(profile.get("postUpdate")?);

        assert_true(profile2.get("prePersist")?);
        assert_true(profile2.get("postPersist")?);
        assert_false(profile2.get("preUpdate")?);
        assert_false(profile2.get("postUpdate")?);

        this.dm().call("remove", args![user])?;
        this.dm().call("flush", &[])?;

        assert_true(user.get("preRemove")?);
        assert_true(user.get("postRemove")?);

        assert_true(user.get("profile")?.get("preRemove")?);
        assert_true(user.get("profile")?.get("postRemove")?);

        assert_true(user.get("profile")?.get("profile")?.get("preRemove")?);
        assert_true(user.get("profile")?.get("profile")?.get("postRemove")?);

        assert_true(user.get("profiles")?.at(0)?.get("preRemove")?);
        assert_true(user.get("profiles")?.at(0)?.get("postRemove")?);
        Ok(())
    });
}

#[test]
fn testReferences() {
    run(&TEST, "testReferences", |this| {
        let mut user = createUser(this, &[])?;
        let user2 = createUser(this, args!["maciej", "Maciej Malarz"])?;

        user.write(&[property_step("friends"), Step::Push], &user2)?;
        this.dm().call("flush", &[])?;

        assert_true(user.get("preFlush")?);
        assert_true(user.get("preUpdate")?);
        assert_true(user.get("postUpdate")?);
        assert_false(user2.get("preUpdate")?);
        assert_false(user2.get("postUpdate")?);
        Ok(())
    });
}

#[test]
fn testEventsNotFiredForInverseSide() {
    run(&TEST, "testEventsNotFiredForInverseSide", |this| {
        let customer = new(CUSTOMER, &[])?;
        let cart = new(CART, &[])?;

        this.dm().call("persist", args![customer])?;
        this.dm().call("persist", args![cart])?;
        this.dm().call("flush", &[])?;

        customer.set("cart", &cart)?;
        cart.set("customer", &customer)?;
        this.dm().call("flush", &[])?;

        assert_false(customer.get("postUpdate")?);
        assert_true(cart.get("postUpdate")?);
        Ok(())
    });
}

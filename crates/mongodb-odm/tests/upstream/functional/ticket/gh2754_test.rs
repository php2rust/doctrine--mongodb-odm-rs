//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH2754Test.php

use crate::php::*;

const GH2754_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2754User";
const GH2754_PROFILE: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2754Profile";
const GH2754_FRIEND: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2754Friend";
const GH2754_FRIEND_REQUEST: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2754FriendRequest";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH2754_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            typed_property(
                "profile",
                "?Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2754Profile",
            )
            .default(Value::Null)
            .attribute("EmbedOne", named! { targetDocument: GH2754_PROFILE }),
        )
        .declare();
    class(GH2754_PROFILE)
        .attribute("EmbeddedDocument", named! {})
        .property(
            typed_property("friends", "Doctrine\\Common\\Collections\\Collection")
                .attribute("EmbedMany", named! { targetDocument: GH2754_FRIEND }),
        )
        .property(
            typed_property(
                "friendsPending",
                "Doctrine\\Common\\Collections\\Collection",
            )
            .attribute(
                "EmbedMany",
                named! { targetDocument: GH2754_FRIEND_REQUEST },
            ),
        )
        .method("__construct", |this, _| {
            this.set("friends", new(ARRAY_COLLECTION, &[])?)?;
            this.set("friendsPending", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH2754_FRIEND)
        .attribute("EmbeddedDocument", named! {})
        .property(typed_property("name", "string").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH2754_FRIEND_REQUEST)
        .attribute("EmbeddedDocument", named! {})
        .property(typed_property("name", "string").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH2754Test",
    ..TestClass::BASE
};

#[test]
fn testSiblingCollectionsWithSharedPrefixArePersisted() {
    run(
        &TEST,
        "testSiblingCollectionsWithSharedPrefixArePersisted",
        |this| {
            let mut user = new(GH2754_USER, &[])?;
            user.set("profile", new(GH2754_PROFILE, &[])?)?;
            user.get("profile")?
                .get("friends")?
                .call("add", args![new(GH2754_FRIEND, args!["alice"])?])?;
            user.get("profile")?
                .get("friendsPending")?
                .call("add", args![new(GH2754_FRIEND_REQUEST, args!["bob"])?])?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("find", args![GH2754_USER, user.get("id")?])?;
            assert_not_null(&user);

            // Replace both sibling collections within the same flush. The field name "friends"
            // is a prefix of "friendsPending", which previously caused the latter to be dropped.
            user.get("profile")?.set(
                "friends",
                new(
                    ARRAY_COLLECTION,
                    args![array![new(GH2754_FRIEND, args!["carol"])?]],
                )?,
            )?;
            user.get("profile")?.set(
                "friendsPending",
                new(
                    ARRAY_COLLECTION,
                    args![array![
                        new(GH2754_FRIEND_REQUEST, args!["dave"])?,
                        new(GH2754_FRIEND_REQUEST, args!["erin"])?
                    ]],
                )?,
            )?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            user = this
                .dm()
                .call("find", args![GH2754_USER, user.get("id")?])?;
            assert_not_null(&user);
            assert_count(1, user.get("profile")?.get("friends")?);
            assert_count(2, user.get("profile")?.get("friendsPending")?);
            assert_same(
                "dave",
                user.get("profile")?
                    .get("friendsPending")?
                    .at(0)?
                    .get("name")?,
            );
            assert_same(
                "erin",
                user.get("profile")?
                    .get("friendsPending")?
                    .at(1)?
                    .get("name")?,
            );
            Ok(())
        },
    );
}

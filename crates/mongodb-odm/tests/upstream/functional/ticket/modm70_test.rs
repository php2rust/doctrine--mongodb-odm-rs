//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM70Test.php

use crate::php::*;

const AVATAR: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Avatar";
const AVATAR_PART: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\AvatarPart";

/// The classes of the file.
pub fn declare() {
    class(AVATAR)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { name: "na", r#type: "string" }),
        )
        .property(
            property("sex")
                .protected()
                .attribute("Field", named! { name: "sex", r#type: "int" }),
        )
        .property(property("avatarParts").protected().attribute(
            "EmbedMany",
            named! { targetDocument: AVATAR_PART, name: "aP" },
        ))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let sex = param(a, 1);
            let avatar_parts = param(a, 2);
            this.set("name", &name)?;
            this.set("sex", &sex)?;
            this.set("avatarParts", &avatar_parts)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getSex", |this, _| this.get("sex"))
        .method("setSex", |this, a| {
            let sex = param(a, 0);
            this.set("sex", &sex)?;
            Ok(Value::Null)
        })
        .method("getAvatarParts", |this, _| this.get("avatarParts"))
        .method("addAvatarPart", |this, a| {
            let part = param(a, 0);
            this.clone()
                .write(&[property_step("avatarParts"), Step::Push], &part)?;
            Ok(Value::Null)
        })
        .method("setAvatarParts", |this, a| {
            let parts = param(a, 0);
            this.set("avatarParts", &parts)?;
            Ok(Value::Null)
        })
        .method("removeAvatarPart", |this, a| {
            let part = param(a, 0);
            let key_value = array_search(args![part, this.get("avatarParts")?])?;
            if identical(&key_value, false) {
                return Ok(Value::Null);
            }

            this.clone()
                .unset(&[property_step("avatarParts"), at(&key_value)])?;
            Ok(Value::Null)
        })
        .declare();
    class(AVATAR_PART)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("color")
                .protected()
                .attribute("Field", named! { name: "col", r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let color = param(a, 0);
            this.set("color", &color)?;
            Ok(Value::Null)
        })
        .method("getColor", |this, _| this.get("color"))
        .method("setColor", |this, a| {
            let color = param(a, 0);
            this.set("color", &color)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM70Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let avatar = new(
            AVATAR,
            args!["Test", 1, array![new(AVATAR_PART, args!["#000"])?]],
        )?;

        this.dm().call("persist", args![avatar])?;
        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![avatar])?;

        avatar.call("addAvatarPart", args![new(AVATAR_PART, args!["#FFF"])?])?;

        this.dm().call("flush", &[])?;
        this.dm().call("refresh", args![avatar])?;

        let parts = avatar.call("getAvatarParts", &[])?;
        assert_count(2, &parts);
        assert_equals("#FFF", parts.at(1)?.call("getColor", &[])?);
        Ok(())
    });
}

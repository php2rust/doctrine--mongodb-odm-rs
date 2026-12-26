//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM65Test.php

use crate::php::*;

const MODM65_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM65User";
const MODM65_SOCIAL_NETWORK_USER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM65SocialNetworkUser";

/// The classes of the file.
pub fn declare() {
    class(MODM65_USER)
        .attribute("Document", named! { collection: "modm65_users" })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("socialNetworkUser")
            .attribute("EmbedOne", named! { discriminatorField: "php", discriminatorMap: array! { "fbu" => MODM65_SOCIAL_NETWORK_USER }, name: "snu" }))
        .declare();
    class(MODM65_SOCIAL_NETWORK_USER)
        .attribute("EmbeddedDocument", named! {})
        .property(property("firstName").attribute("Field", named! { name: "fN", r#type: "string" }))
        .property(property("lastName").attribute("Field", named! { name: "lN", r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM65Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let mut user = new(MODM65_USER, &[])?;
        user.set("socialNetworkUser", new(MODM65_SOCIAL_NETWORK_USER, &[])?)?;
        user.get("socialNetworkUser")?
            .set("firstName", "Jonathan")?;
        user.get("socialNetworkUser")?.set("lastName", "Wage")?;
        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        user = this
            .dm()
            .call("getDocumentCollection", args![MODM65_USER])?
            .call("findOne", &[])?;
        assert_true(isset(|| Ok(user.at("snu")?.at("lN")?)));
        assert_true(isset(|| Ok(user.at("snu")?.at("fN")?)));

        user = this
            .dm()
            .call("find", args![MODM65_USER, user.at("_id")?])?;
        assert_equals("Jonathan", user.get("socialNetworkUser")?.get("firstName")?);
        assert_equals("Wage", user.get("socialNetworkUser")?.get("lastName")?);
        Ok(())
    });
}

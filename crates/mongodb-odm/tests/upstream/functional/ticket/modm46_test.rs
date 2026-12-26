//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM46Test.php

use crate::php::*;

const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const MODM46_A: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM46A";
const MODM46_AB: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM46AB";

/// The classes of the file.
pub fn declare() {
    class(MODM46_A)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("b")
                .attribute("EmbedOne", named! { targetDocument: MODM46_AB })
                .attribute("AlsoLoad", named! { value: "c" }),
        )
        .declare();
    class(MODM46_AB)
        .attribute("EmbeddedDocument", named! {})
        .property(property("value").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM46Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let mut a_value =
            array! { "_id" => new(OBJECT_ID, &[])?, "c" => array! { "value" => "value" } };
        this.dm()
            .call("getDocumentCollection", args![MODM46_A])?
            .call("insertOne", args![a_value])?;

        a_value = this
            .dm()
            .call("find", args![MODM46_A, a_value.at("_id")?])?;

        assert_true(isset(|| Ok(a_value.get("b")?)));
        assert_equals("value", a_value.get("b")?.get("value")?);
        Ok(())
    });
}

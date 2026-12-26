//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM47Test.php

use crate::php::*;

const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const MODM47_A: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM47A";

/// The classes of the file.
pub fn declare() {
    class(MODM47_A)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("b")
                .default("tmp")
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("renameC", |this, a| {
            let c = param(a, 0);
            this.set("b", &c)?;
            Ok(Value::Null)
        })
        .method_attribute("renameC", "AlsoLoad", named! { value: "c" })
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM47Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let mut a_value = array! { "_id" => new(OBJECT_ID, &[])?, "c" => "c value" };
        this.dm()
            .call("getDocumentCollection", args![MODM47_A])?
            .call("insertOne", args![a_value])?;

        a_value = this
            .dm()
            .call("find", args![MODM47_A, a_value.at("_id")?])?;
        assert_equals("c value", a_value.get("b")?);
        Ok(())
    });
}

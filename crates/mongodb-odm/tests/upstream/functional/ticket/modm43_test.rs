//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM43Test.php

use crate::php::*;

const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const PERSON: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\Person";

/// The classes of the file.
pub fn declare() {
    class(PERSON)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("firstName").attribute("Field", named! { r#type: "string" }))
        .property(property("lastName").attribute("Field", named! { r#type: "string" }))
        .method("preLoad", |_, a| {
            let mut e = param(a, 0);
            let data_owner = e.clone();
            let mut data = e.call("getData", &[])?;
            if !isset(|| Ok(data.at("name")?)) {
                return Ok(Value::Null);
            }

            e = explode(args![" ", data.at("name")?])?;
            data.write(&[at("firstName")], e.at(0)?)?;
            data_owner.call("setData", args![data])?;
            data.write(&[at("lastName")], e.at(1)?)?;
            data_owner.call("setData", args![data])?;
            Ok(Value::Null)
        })
        .method_attribute("preLoad", "PreLoad", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM43Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let person = array! { "_id" => new(OBJECT_ID, &[])?, "name" => "Jonathan Wage" };
        this.dm()
            .call("getDocumentCollection", args![PERSON])?
            .call("insertOne", args![person])?;
        let user = this.dm().call("find", args![PERSON, person.at("_id")?])?;
        assert_equals("Jonathan", user.get("firstName")?);
        assert_equals("Wage", user.get("lastName")?);
        Ok(())
    });
}

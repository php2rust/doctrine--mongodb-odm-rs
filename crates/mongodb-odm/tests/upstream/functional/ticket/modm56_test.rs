//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM56Test.php

use crate::php::*;

const MODM56_PARENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM56Parent";
const MODM56_CHILD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM56Child";
const UTC_DATE_TIME: &str = "MongoDB\\BSON\\UTCDateTime";
const DATE_TIME: &str = "DateTime";

/// The classes of the file.
pub fn declare() {
    class(MODM56_PARENT)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("updatedAt").attribute("Field", named! { r#type: "date" }))
        .property(
            property("children")
                .default(array![])
                .attribute("EmbedMany", named! { targetDocument: MODM56_CHILD }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("preUpdate", |this, _| {
            this.set("updatedAt", new(DATE_TIME, &[])?)?;
            Ok(Value::Null)
        })
        .method_attribute("preUpdate", "PreUpdate", named! {})
        .declare();
    class(MODM56_CHILD)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM56Test",
    ..TestClass::BASE
};

#[test]
fn testTest() {
    run(&TEST, "testTest", |this| {
        let mut parent = new(MODM56_PARENT, args!["Parent"])?;
        this.dm().call("persist", args![parent])?;
        this.dm().call("flush", &[])?;

        let child_one = new(MODM56_CHILD, args!["Child One"])?;
        parent.write(&[property_step("children"), Step::Push], &child_one)?;

        let child_two = new(MODM56_CHILD, args!["Child Two"])?;
        parent.write(&[property_step("children"), Step::Push], &child_two)?;
        this.dm().call("flush", &[])?;

        let test = this
            .dm()
            .call("getDocumentCollection", args![MODM56_PARENT])?
            .call("findOne", &[])?;

        assert_equals("Parent", test.at("name")?);
        assert_instance_of(UTC_DATE_TIME, test.at("updatedAt")?);
        assert_count(2, test.at("children")?);
        assert_equals("Child One", test.at("children")?.at(0)?.at("name")?);
        assert_equals("Child Two", test.at("children")?.at(1)?.at("name")?);
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/PrePersistTest.php

use crate::php::*;

const PRE_PERSIST_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\PrePersistTestDocument";

/// The classes of the file.
pub fn declare() {
    class(PRE_PERSIST_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("prePersist"))
        .property(property("preUpdate"))
        .property(property("id").attribute("Id", named! {}))
        .property(property("field").attribute("Field", named! { r#type: "string" }))
        .method("prePersist", |this, _| {
            this.set(
                "prePersist",
                ops::add(&this.get("prePersist")?, &Value::Int(1))?,
            )?;
            Ok(Value::Null)
        })
        .method_attribute("prePersist", "PrePersist", named! {})
        .method("preUpdate", |this, _| {
            this.set(
                "preUpdate",
                ops::add(&this.get("preUpdate")?, &Value::Int(1))?,
            )?;
            Ok(Value::Null)
        })
        .method_attribute("preUpdate", "PreUpdate", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\PrePersistTest",
    ..TestClass::BASE
};

#[test]
fn testPrePersist() {
    run(&TEST, "testPrePersist", |this| {
        let test = new(PRE_PERSIST_TEST_DOCUMENT, &[])?;
        this.dm().call("persist", args![test])?;
        this.dm().call("persist", args![test])?;
        this.dm().call("flush", &[])?;
        this.dm().call("flush", &[])?;

        assert_equals(1, test.get("prePersist")?);

        test.set("field", "test")?;

        this.dm().call("flush", &[])?;
        this.dm().call("flush", &[])?;

        assert_equals(1, test.get("preUpdate")?);
        Ok(())
    });
}

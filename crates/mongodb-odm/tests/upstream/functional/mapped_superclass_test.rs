//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/MappedSuperclassTest.php

use crate::php::*;

const DOCUMENT_SUB_CLASS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DocumentSubClass";
const MAPPED_SUPERCLASS_RELATED1: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MappedSuperclassRelated1";
const MAPPED_SUPERCLASS_BASE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MappedSuperclassBase";

/// The classes of the file.
pub fn declare() {
    class(MAPPED_SUPERCLASS_BASE)
        .attribute("MappedSuperclass", named! {})
        .property(
            property("mapped1")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("mapped2")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("mappedRelated1").private().attribute(
            "ReferenceOne",
            named! { targetDocument: MAPPED_SUPERCLASS_RELATED1 },
        ))
        .method("setMapped1", |this, a| {
            let val = param(a, 0);
            this.set("mapped1", &val)?;
            Ok(Value::Null)
        })
        .method("getMapped1", |this, _| this.get("mapped1"))
        .method("setMapped2", |this, a| {
            let val = param(a, 0);
            this.set("mapped2", &val)?;
            Ok(Value::Null)
        })
        .method("getMapped2", |this, _| this.get("mapped2"))
        .method("setMappedRelated1", |this, a| {
            let mapped_related1 = param(a, 0);
            this.set("mappedRelated1", &mapped_related1)?;
            Ok(Value::Null)
        })
        .method("getMappedRelated1", |this, _| this.get("mappedRelated1"))
        .declare();
    class(MAPPED_SUPERCLASS_RELATED1)
        .attribute("Document", named! {})
        .property(
            property("id")
                .private()
                .attribute("Id", named! { strategy: "none" }),
        )
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("setId", |this, a| {
            let id = param(a, 0);
            this.set("id", &id)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .declare();
    class(DOCUMENT_SUB_CLASS)
        .extends(MAPPED_SUPERCLASS_BASE)
        .attribute("Document", named! {})
        .property(
            property("id")
                .private()
                .attribute("Id", named! { strategy: "none" }),
        )
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .method("setId", |this, a| {
            let id = param(a, 0);
            this.set("id", &id)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\MappedSuperclassTest",
    ..TestClass::BASE
};

#[test]
fn testCRUD() {
    run(&TEST, "testCRUD", |this| {
        let e = new(DOCUMENT_SUB_CLASS, &[])?;
        e.call("setId", args![1])?;
        e.call("setName", args!["Roman"])?;
        e.call("setMapped1", args![42])?;
        e.call("setMapped2", args!["bar"])?;

        let related = new(MAPPED_SUPERCLASS_RELATED1, &[])?;
        related.call("setId", args![1])?;
        related.call("setName", args!["Related"])?;
        e.call("setMappedRelated1", args![related])?;

        this.dm().call("persist", args![related])?;
        this.dm().call("persist", args![e])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let e2 = this.dm().call("find", args![DOCUMENT_SUB_CLASS, 1])?;
        assert_not_null(&e2);
        assert_equals(1, e2.call("getId", &[])?);
        assert_equals("Roman", e2.call("getName", &[])?);
        assert_not_null(e2.call("getMappedRelated1", &[])?);
        assert_instance_of(
            MAPPED_SUPERCLASS_RELATED1,
            e2.call("getMappedRelated1", &[])?,
        );
        assert_equals(42, e2.call("getMapped1", &[])?);
        assert_equals("bar", e2.call("getMapped2", &[])?);
        Ok(())
    });
}

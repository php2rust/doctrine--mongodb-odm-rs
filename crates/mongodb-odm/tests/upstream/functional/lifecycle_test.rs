//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/LifecycleTest.php

use crate::php::*;

const PARENT_OBJECT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ParentObject";
const CHILD_OBJECT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildObject";
const CHILD_EMBEDDED_OBJECT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChildEmbeddedObject";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(PARENT_OBJECT)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(property("children").private().attribute(
            "ReferenceMany",
            named! { targetDocument: CHILD_OBJECT, cascade: "all" },
        ))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("childEmbedded")
                .private()
                .attribute("EmbedOne", named! { targetDocument: CHILD_EMBEDDED_OBJECT }),
        )
        .property(property("child").private())
        .method("__construct", |this, a| {
            let name = param(a, 0);
            let child = param(a, 1);
            let child_embedded = param(a, 2);
            this.set("name", &name)?;
            this.set("child", &child)?;
            this.set("childEmbedded", &child_embedded)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("prePersistPreUpdate", |this, _| {
            this.set(
                "children",
                new(ARRAY_COLLECTION, args![array![this.get("child")?]])?,
            )?;
            Ok(Value::Null)
        })
        .method_attribute("prePersistPreUpdate", "PrePersist", named! {})
        .method_attribute("prePersistPreUpdate", "PreUpdate", named! {})
        .method("preUpdate", |this, _| {
            this.get("childEmbedded")?
                .call("setName", args!["changed"])?;
            Ok(Value::Null)
        })
        .method_attribute("preUpdate", "PreUpdate", named! {})
        .method("getChildren", |this, _| this.get("children"))
        .method("getChildEmbedded", |this, _| this.get("childEmbedded"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(CHILD_OBJECT)
        .attribute("Document", named! {})
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .declare();
    class(CHILD_EMBEDDED_OBJECT)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("name")
                .private()
                .attribute("Field", named! { r#type: "string" }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getName", |this, _| this.get("name"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\LifecycleTest",
    ..TestClass::BASE
};

#[test]
fn testEventOnDoubleFlush() {
    run(&TEST, "testEventOnDoubleFlush", |this| {
        let mut parent = new(
            PARENT_OBJECT,
            args![
                "parent",
                new(CHILD_OBJECT, args!["child"])?,
                new(CHILD_EMBEDDED_OBJECT, args!["child embedded"])?
            ],
        )?;
        this.dm().call("persist", args![parent])?;
        this.dm().call("flush", &[])?;

        assert_count(1, parent.call("getChildren", &[])?);

        parent.call("setName", args!["parent #changed"])?;

        this.dm().call("flush", &[])?;
        this.dm().call("flush", &[])?;

        assert_count(1, parent.call("getChildren", &[])?);

        this.dm().call("clear", &[])?;

        parent = this
            .dm()
            .call("getRepository", args![PARENT_OBJECT])?
            .call("find", args![parent.call("getId", &[])?])?;
        assert_not_null(&parent);
        assert_equals("parent #changed", parent.call("getName", &[])?);
        assert_count(1, parent.call("getChildren", &[])?);
        assert_equals(
            "changed",
            parent.call("getChildEmbedded", &[])?.call("getName", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testEventEmptyFlush() {
    run(&TEST, "testEventEmptyFlush", |this| {
        let mut parent = new(
            PARENT_OBJECT,
            args![
                "parent",
                new(CHILD_OBJECT, args!["child"])?,
                new(CHILD_EMBEDDED_OBJECT, args!["child embedded"])?
            ],
        )?;

        this.dm().call("persist", args![parent])?;
        this.dm().call("flush", &[])?;

        parent.call("setName", args!["parent #changed"])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        parent = this
            .dm()
            .call("getRepository", args![PARENT_OBJECT])?
            .call("find", args![parent.call("getId", &[])?])?;
        assert_not_null(&parent);
        assert_count(1, parent.call("getChildren", &[])?);
        Ok(())
    });
}

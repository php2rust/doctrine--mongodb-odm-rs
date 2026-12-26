//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1229Test.php

use crate::php::{test_case as base, *};

const GH1229_PARENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1229Parent";
const GH1229_CHILD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1229Child";
const GH1229_CHILD_TYPE_B: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1229ChildTypeB";
const GH1229_PARENT_CLASSNAME: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1229Parent";
const GH1229_CHILD_CLASSNAME: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1229Child";
const GH1229_CHILD_TYPE_B_CLASSNAME: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1229ChildTypeB";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH1229_PARENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("children")
                .protected()
                .attribute("EmbedMany", named! { discriminatorField: "_class" }),
        )
        .method("__construct", |this, _| {
            this.set("children", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("getChildren", |this, _| {
            this.get("children")?.call("toArray", &[])
        })
        .method("addChild", |this, a| {
            let child = param(a, 0);
            child.call(
                "setOrder",
                args![Value::Int(this.get("children")?.count()?)],
            )?;
            this.get("children")?.call("add", args![child])?;
            Ok(Value::Null)
        })
        .method("removeChild", |this, a| {
            let child = param(a, 0);
            this.get("children")?.call("removeElement", args![child])?;
            this.call("reorderChildren", args![child.call("getOrder", &[])?, -1])?;
            Ok(Value::Null)
        })
        .method("reorderChildren", |this, a| {
            let starting = param(a, 0);
            let change = param(a, 1);
            for (_, child) in this.get("children")?.each()? {
                if ops::compare(&child.call("getOrder", &[])?, &starting.clone()).is_lt() {
                    continue;
                }

                child.call(
                    "setOrder",
                    args![ops::add(&child.call("getOrder", &[])?, &change.clone())?],
                )?;
            }
            Ok(Value::Null)
        })
        .declare();
    class(GH1229_CHILD)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("order")
                .default(0)
                .attribute("Field", named! { r#type: "int" }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getOrder", |this, _| this.get("order"))
        .method("setOrder", |this, a| {
            let order = param(a, 0);
            this.set("order", &order)?;

            Ok(this.clone())
        })
        .declare();
    class(GH1229_CHILD_TYPE_B)
        .extends(GH1229_CHILD)
        .attribute("EmbeddedDocument", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1229Test",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    let first_parent = new(GH1229_PARENT, &[])?;
    this.dm().call("persist", args![first_parent])?;

    let second_parent = new(GH1229_PARENT, &[])?;
    this.dm().call("persist", args![second_parent])?;

    first_parent.call("addChild", args![new(GH1229_CHILD, args!["type a"])?])?;
    first_parent.call(
        "addChild",
        args![new(GH1229_CHILD_TYPE_B, args!["type b"])?],
    )?;

    this.dm().call("flush", &[])?;
    this.dm().call("clear", &[])?;

    this.set("firstParentId", first_parent.get("id")?)?;
    this.set("secondParentId", second_parent.get("id")?)?;
    Ok(Value::Null)
}

#[test]
fn testMethodAWithoutClone() {
    run(&TEST, "testMethodAWithoutClone", |this| {
        let mut first_parent = this.dm().call(
            "find",
            args![GH1229_PARENT_CLASSNAME, this.get("firstParentId")?],
        )?;

        assert_not_null(&first_parent);

        let mut second_parent = this.dm().call(
            "find",
            args![GH1229_PARENT_CLASSNAME, this.get("secondParentId")?],
        )?;

        assert_not_null(&second_parent);

        for (_, child) in first_parent.call("getChildren", &[])?.each()? {
            if !identical(child.call("getOrder", &[])?, 0) {
                continue;
            }

            first_parent.call("removeChild", args![child])?;
            second_parent.call("addChild", args![child])?;

            this.dm().call("flush", &[])?;
            let actual_children = second_parent.call("getChildren", &[])?;

            assert_not_same(&actual_children, &child);

            let list = this
                .uow()
                .call("getParentAssociation", args![end(args![actual_children])?])?;
            let parent = list.at(1)?;
            assert_same(this.get("secondParentId")?, parent.get("id")?);
        }

        this.dm().call("clear", &[])?;

        first_parent = this.dm().call(
            "find",
            args![GH1229_PARENT_CLASSNAME, this.get("firstParentId")?],
        )?;

        assert_not_null(&first_parent);
        assert_empty(first_parent.call("getChildren", &[])?);

        second_parent = this.dm().call(
            "find",
            args![GH1229_PARENT_CLASSNAME, this.get("secondParentId")?],
        )?;

        assert_not_null(&second_parent);
        assert_count(2, second_parent.call("getChildren", &[])?);

        let children = second_parent.call("getChildren", &[])?;

        assert_instance_of(GH1229_CHILD_CLASSNAME, children.at(0)?);
        assert_instance_of(GH1229_CHILD_TYPE_B_CLASSNAME, children.at(1)?);
        Ok(())
    });
}

#[test]
fn testMethodAWithClone() {
    run(&TEST, "testMethodAWithClone", |this| {
        let mut first_parent = this.dm().call(
            "find",
            args![GH1229_PARENT_CLASSNAME, this.get("firstParentId")?],
        )?;

        assert_not_null(&first_parent);

        let mut second_parent = this.dm().call(
            "find",
            args![GH1229_PARENT_CLASSNAME, this.get("secondParentId")?],
        )?;

        assert_not_null(&second_parent);

        for (_, child) in first_parent.call("getChildren", &[])?.each()? {
            if !identical(child.call("getOrder", &[])?, 0) {
                continue;
            }

            first_parent.call("removeChild", args![child])?;
            second_parent.call("addChild", args![clone_object(&child)?])?;

            this.dm().call("flush", &[])?;
        }

        this.dm().call("clear", &[])?;

        first_parent = this.dm().call(
            "find",
            args![GH1229_PARENT_CLASSNAME, this.get("firstParentId")?],
        )?;

        assert_not_null(&first_parent);
        assert_empty(first_parent.call("getChildren", &[])?);

        second_parent = this.dm().call(
            "find",
            args![GH1229_PARENT_CLASSNAME, this.get("secondParentId")?],
        )?;

        assert_not_null(&second_parent);
        assert_count(2, second_parent.call("getChildren", &[])?);

        let children = second_parent.call("getChildren", &[])?;

        assert_instance_of(GH1229_CHILD_CLASSNAME, children.at(0)?);
        assert_instance_of(GH1229_CHILD_TYPE_B_CLASSNAME, children.at(1)?);
        Ok(())
    });
}

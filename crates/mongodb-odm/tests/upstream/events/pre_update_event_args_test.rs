//! Upstream: doctrine/mongodb-odm tests/Tests/Events/PreUpdateEventArgsTest.php

use crate::php::*;

const EVENTS_PREUPDATE: &str = "preUpdate";
const CHANGE_SET_IS_UPDATED_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Events\\ChangeSetIsUpdatedListener";
const ARTICLE: &str = "Documents\\Article";
const COLLECTIONS_ARE_IN_CHANGE_SET_LISTENER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Events\\CollectionsAreInChangeSetListener";
const BOOK: &str = "Documents\\Book";
const CHAPTER: &str = "Documents\\Chapter";
const PAGE: &str = "Documents\\Page";

/// The classes of the file.
pub fn declare() {
    class(CHANGE_SET_IS_UPDATED_LISTENER)
        .method("preUpdate", |_, a| {
            let e = param(a, 0);
            e.call("setNewValue", args!["body", "Changed"])?;
            Ok(Value::Null)
        })
        .declare();
    class(COLLECTIONS_ARE_IN_CHANGE_SET_LISTENER)
        .property(
            typed_property("allowed", "array")
                .private()
                .default(array![BOOK, CHAPTER]),
        )
        .method("checkOnly", |this, a| {
            let allowed = param(a, 0);
            this.set("allowed", &allowed)?;
            Ok(Value::Null)
        })
        .method("preUpdate", |this, a| {
            let e = param(a, 0);
            {
                let subject = get_class(args![e.call("getDocument", &[])?])?;
                if equal(&subject, BOOK) {
                    if in_array(args![BOOK, this.get("allowed")?, true])?.is_truthy() {
                        assert_true(e.call("hasChangedField", args!["chapters"])?);
                    }
                } else if equal(&subject, CHAPTER) {
                    if in_array(args![CHAPTER, this.get("allowed")?, true])?.is_truthy() {
                        assert_true(e.call("hasChangedField", args!["pages"])?);
                    }
                }
            }
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Events\\PreUpdateEventArgsTest",
    ..TestClass::BASE
};

#[test]
fn testChangeSetIsUpdated() {
    run(&TEST, "testChangeSetIsUpdated", |this| {
        this.dm().call("getEventManager", &[])?.call(
            "addEventListener",
            args![EVENTS_PREUPDATE, new(CHANGE_SET_IS_UPDATED_LISTENER, &[])?],
        )?;

        let mut a_value = new(ARTICLE, &[])?;
        a_value.call("setTitle", args!["Title"])?;
        this.dm().call("persist", args![a_value])?;
        this.dm().call("flush", &[])?;
        a_value.call("setBody", args!["Body"])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;
        a_value = this
            .dm()
            .call("find", args![ARTICLE, a_value.call("getId", &[])?])?;
        assert_equals("Changed", a_value.call("getBody", &[])?);
        Ok(())
    });
}

#[test]
fn testCollectionsAreInChangeSet() {
    run(&TEST, "testCollectionsAreInChangeSet", |this| {
        let mut chapter = Value::Null;
        let mut chapter2 = Value::Null;
        let listener = new(COLLECTIONS_ARE_IN_CHANGE_SET_LISTENER, &[])?;
        this.dm()
            .call("getEventManager", &[])?
            .call("addEventListener", args![EVENTS_PREUPDATE, listener])?;

        let book = new(BOOK, &[])?;
        book.get("chapters")?.call(
            "add",
            args![{
                chapter = new(CHAPTER, args!["A"])?;
                chapter.clone()
            }],
        )?;
        chapter
            .get("pages")?
            .call("add", args![new(PAGE, args![1])?])?;
        chapter
            .get("pages")?
            .call("add", args![new(PAGE, args![2])?])?;

        this.dm().call("persist", args![book])?;
        this.dm().call("flush", &[])?;

        book.get("chapters")?.call(
            "add",
            args![{
                chapter2 = new(CHAPTER, args!["B"])?;
                chapter2.clone()
            }],
        )?;
        chapter
            .get("pages")?
            .call("add", args![new(PAGE, args![3])?])?;
        this.dm().call("flush", &[])?;

        listener.call("checkOnly", args![array![CHAPTER]])?;
        chapter.unset(&[property_step("pages"), at(0)])?;
        this.dm().call("flush", &[])?;

        listener.call("checkOnly", args![array![BOOK]])?;

        book.get("chapters")?
            .call("removeElement", args![chapter2])?;
        this.dm().call("flush", &[])?;

        book.get("chapters")?.call("clear", &[])?;
        this.dm().call("flush", &[])?;
        Ok(())
    });
}

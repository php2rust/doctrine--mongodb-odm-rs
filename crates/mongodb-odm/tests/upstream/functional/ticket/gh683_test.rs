//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH683Test.php

use crate::php::*;

const PARENT_DOCUMENT: &str = "Documents\\Functional\\Ticket\\GH683\\ParentDocument";
const EMBEDDED_SUB_DOCUMENT1: &str = "Documents\\Functional\\Ticket\\GH683\\EmbeddedSubDocument1";
const EMBEDDED_SUB_DOCUMENT2: &str = "Documents\\Functional\\Ticket\\GH683\\EmbeddedSubDocument2";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH683Test",
    ..TestClass::BASE
};

#[test]
fn testEmbedOne() {
    run(&TEST, "testEmbedOne", |this| {
        let mut parent = new(PARENT_DOCUMENT, &[])?;
        parent.set("name", "Parent")?;

        let sub1 = new(EMBEDDED_SUB_DOCUMENT1, &[])?;
        sub1.set("name", "Sub 1")?;

        parent.set("embedOne", &sub1)?;

        this.dm().call("persist", args![parent])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let id = parent.get("id")?;

        parent = this
            .dm()
            .call("find", args![get_class(args![parent])?, id])?;
        assert_instance_of(&text(&get_class(args![sub1])?), parent.get("embedOne")?);
        Ok(())
    });
}

#[test]
fn testEmbedMany() {
    run(&TEST, "testEmbedMany", |this| {
        let mut parent = new(PARENT_DOCUMENT, &[])?;
        parent.set("name", "Parent")?;

        let sub1 = new(EMBEDDED_SUB_DOCUMENT1, &[])?;
        sub1.set("name", "Sub 1")?;

        let sub2 = new(EMBEDDED_SUB_DOCUMENT2, &[])?;
        sub2.set("name", "Sub 2")?;

        parent.set("embedMany", new(ARRAY_COLLECTION, &[])?)?;
        parent.get("embedMany")?.call("add", args![sub1])?;
        parent.get("embedMany")?.call("add", args![sub2])?;

        this.dm().call("persist", args![parent])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let id = parent.get("id")?;

        parent = this
            .dm()
            .call("find", args![get_class(args![parent])?, id])?;
        let first_sub = parent.get("embedMany")?.call("get", args![0])?;
        let second_sub = parent.get("embedMany")?.call("get", args![1])?;
        assert_instance_of(&text(&get_class(args![sub1])?), &first_sub);
        assert_instance_of(&text(&get_class(args![sub2])?), &second_sub);
        Ok(())
    });
}

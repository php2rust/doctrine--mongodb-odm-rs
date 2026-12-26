//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1152Test.php

use crate::php::*;

const GH1152_LISTENER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1152Listener";
const EVENTS_POSTLOAD: &str = "postLoad";
const GH1152_PARENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1152Parent";
const GH1152_CHILD: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1152Child";
const GH1152_PARENT_CLASSNAME: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1152Parent";

/// The classes of the file.
pub fn declare() {
    class(GH1152_PARENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("child").attribute("EmbedOne", named! { targetDocument: GH1152_CHILD }))
        .declare();
    class(GH1152_CHILD)
        .attribute("EmbeddedDocument", named! {})
        .property(property("parentAssociation"))
        .declare();
    class(GH1152_LISTENER)
        .method("postLoad", |_, a| {
            let args_value = param(a, 0);
            let dm = args_value.call("getDocumentManager", &[])?;
            let document = args_value.call("getDocument", &[])?;

            if !document.is(GH1152_CHILD) {
                return Ok(Value::Null);
            }

            document.set(
                "parentAssociation",
                dm.call("getUnitOfWork", &[])?
                    .call("getParentAssociation", args![document])?,
            )?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1152Test",
    ..TestClass::BASE
};

#[test]
fn testParentAssociationsInPostLoad() {
    run(&TEST, "testParentAssociationsInPostLoad", |this| {
        let listener = new(GH1152_LISTENER, &[])?;
        this.dm()
            .call("getEventManager", &[])?
            .call("addEventListener", args![EVENTS_POSTLOAD, listener])?;

        let mut parent = new(GH1152_PARENT, &[])?;
        parent.set("child", new(GH1152_CHILD, &[])?)?;

        this.dm().call("persist", args![parent])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;

        parent = this
            .dm()
            .call("find", args![GH1152_PARENT_CLASSNAME, parent.get("id")?])?;
        assert_not_null(&parent);

        assert_not_null(parent.get("child")?.get("parentAssociation")?);
        let list = parent.get("child")?.get("parentAssociation")?;
        let mapping = list.at(0)?;
        let parent_association = list.at(1)?;
        let field_name = list.at(2)?;

        assert_same(&parent, &parent_association);
        Ok(())
    });
}

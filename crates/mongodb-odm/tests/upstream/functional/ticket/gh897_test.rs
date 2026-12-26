//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH897Test.php

use crate::php::*;

const GH897_A: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH897A";
const GH897_B: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH897B";

/// The classes of the file.
pub fn declare() {
    class(GH897_A)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
    class(GH897_B)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("refOne").attribute("ReferenceOne", named! { targetDocument: GH897_A }))
        .property(property("dm"))
        .method("preFlush", |this, _| {
            if !this.get("refOne")?.is(GH897_A) {
                return Ok(Value::Null);
            }

            let document_a = this.get("refOne")?;
            document_a.set("name", concat(args![document_a.get("name")?, "-changed"]))?;

            let class_value = this
                .get("dm")?
                .call("getClassMetadata", args![get_class(args![document_a])?])?;
            this.get("dm")?.call("getUnitOfWork", &[])?.call(
                "recomputeSingleDocumentChangeSet",
                args![class_value, document_a],
            )?;
            Ok(Value::Null)
        })
        .method_attribute("preFlush", "PreFlush", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH897Test",
    ..TestClass::BASE
};

#[test]
fn testRecomputeSingleDocumentChangesetForManagedDocumentWithoutChangeset() {
    run(
        &TEST,
        "testRecomputeSingleDocumentChangesetForManagedDocumentWithoutChangeset",
        |this| {
            let mut document_a = new(GH897_A, &[])?;
            document_a.set("name", "a")?;
            let mut document_b = new(GH897_B, &[])?;
            document_b.set("name", "b")?;

            this.dm().call("persist", args![document_a])?;
            this.dm().call("persist", args![document_b])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            document_a = this
                .dm()
                .call("find", args![GH897_A, document_a.get("id")?])?;
            document_b = this
                .dm()
                .call("find", args![GH897_B, document_b.get("id")?])?;
            document_b.set("refOne", &document_a)?;

            // Necessary to inject DocumentManager since it is not currently
            // provided in the lifecycle event arguments.
            document_b.set("dm", this.dm())?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            document_a = this
                .dm()
                .call("find", args![GH897_A, document_a.get("id")?])?;

            assert_same("a-changed", document_a.get("name")?);
            Ok(())
        },
    );
}

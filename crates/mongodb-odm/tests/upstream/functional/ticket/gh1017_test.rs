//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1017Test.php

use crate::php::{test_case as base, *};

const GH1017_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1017Document";
const GH1017_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1017EmbeddedDocument";
const UNIT_OF_WORK_STATE_NEW: i64 = 2;

/// The classes of the file.
pub fn declare() {
    class(GH1017_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embedded").attribute(
            "EmbedOne",
            named! { targetDocument: GH1017_EMBEDDED_DOCUMENT },
        ))
        .declare();
    class(GH1017_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1017Test",
    ..TestClass::BASE
};

#[test]
fn testSPLObjectHashCollisionOnReplacingEmbeddedDoc() {
    run(
        &TEST,
        "testSPLObjectHashCollisionOnReplacingEmbeddedDoc",
        |this| {
            let mut i = Value::Null;
            let mut used_hashes = array![];
            let mut owner = new(GH1017_DOCUMENT, &[])?;
            this.dm().call("persist", args![owner])?;
            this.dm().call("flush", &[])?;

            let max_tries = 10.to_value();

            // Keep replacing the embedded object
            // until the same object hash is returned
            {
                i = 0.to_value();
                while ops::compare(&i.clone(), &max_tries.clone()).is_lt() {
                    owner.unset(&[property_step("embedded")])?;

                    owner.set("embedded", new(GH1017_EMBEDDED_DOCUMENT, &[])?)?;
                    let oid = spl_object_id(args![owner.get("embedded")?])?;
                    if in_array(args![oid, used_hashes])?.is_truthy() {
                        // Collision found, let's test state of embedded doc
                        assert_equals(
                            UNIT_OF_WORK_STATE_NEW,
                            this.uow()
                                .call("getDocumentState", args![owner.get("embedded")?])?,
                        );

                        return Ok(());
                    }

                    used_hashes.write(&[Step::Push], &oid)?;
                    this.dm().call("flush", &[])?;
                    i = ops::add(&i.clone(), &Value::Int(1))?;
                }
            }

            // At the time of writing this test,
            // collision was always found when $i == 2
            base::markTestSkipped(
                this,
                args![format!(
                    "No object hash collision encountered after {} tries",
                    text(&max_tries)
                )],
            )?;
            Ok(())
        },
    );
}

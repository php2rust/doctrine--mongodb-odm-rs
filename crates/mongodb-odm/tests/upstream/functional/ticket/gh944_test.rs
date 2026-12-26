//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH944Test.php

use crate::php::*;

const GH944_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH944Document";
const GH944_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH944Embedded";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH944_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "auto" }))
        .property(property("data").attribute("EmbedMany", named! {}))
        .method("__construct", |this, _| {
            this.set("data", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .method("removeByText", |this, a| {
            let text_value = param(a, 0);
            for (_, d) in this.get("data")?.each()? {
                if !identical(d.get("text")?, &text_value) {
                    continue;
                }

                this.get("data")?.call("removeElement", args![d])?;
            }
            Ok(Value::Null)
        })
        .declare();
    class(GH944_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(property("text").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let text_value = param(a, 0);
            this.set("text", &text_value)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH944Test",
    ..TestClass::BASE
};

#[test]
fn testIssue() {
    run(&TEST, "testIssue", |this| {
        let mut d = new(GH944_DOCUMENT, &[])?;
        d.get("data")?
            .call("add", args![new(GH944_EMBEDDED, args!["1"])?])?;
        d.get("data")?
            .call("add", args![new(GH944_EMBEDDED, args!["2"])?])?;
        this.dm().call("persist", args![d])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        d = this
            .dm()
            .call("find", args![get_class(args![d])?, d.get("id")?])?;
        assert_count(2, d.get("data")?);
        d.call("removeByText", args!["1"])?;
        assert_count(1, d.get("data")?);
        this.dm().call("flush", &[])?;

        d = this
            .dm()
            .call("find", args![get_class(args![d])?, d.get("id")?])?;
        assert_count(1, d.get("data")?);
        d.call("removeByText", args!["2"])?;
        assert_empty(d.get("data")?);
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        d = this
            .dm()
            .call("find", args![get_class(args![d])?, d.get("id")?])?;
        assert_empty(d.get("data")?);
        Ok(())
    });
}

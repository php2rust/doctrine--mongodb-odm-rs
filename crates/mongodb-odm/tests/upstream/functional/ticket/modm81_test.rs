//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/MODM81Test.php

use crate::php::*;

const MODM81_TEST_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM81TestDocument";
const MODM81_TEST_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM81TestEmbeddedDocument";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(MODM81_TEST_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(property("embeddedDocuments").protected().attribute(
            "EmbedMany",
            named! { targetDocument: MODM81_TEST_EMBEDDED_DOCUMENT },
        ))
        .method("getId", |this, _| this.get("id"))
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .method("getEmbeddedDocuments", |this, _| {
            this.get("embeddedDocuments")
        })
        .method("setEmbeddedDocuments", |this, a| {
            let documents = param(a, 0);
            this.set(
                "embeddedDocuments",
                new(ARRAY_COLLECTION, args![documents])?,
            )?;
            Ok(Value::Null)
        })
        .declare();
    class(MODM81_TEST_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("message").attribute("Field", named! { r#type: "string" }))
        .property(property("refTodocument1").attribute(
            "ReferenceOne",
            named! { targetDocument: MODM81_TEST_DOCUMENT },
        ))
        .property(property("refTodocument2").attribute(
            "ReferenceOne",
            named! { targetDocument: MODM81_TEST_DOCUMENT },
        ))
        .method("__construct", |this, a| {
            let document1 = param(a, 0);
            let document2 = param(a, 1);
            let message = param(a, 2);
            this.set("refTodocument1", &document1)?;
            this.set("refTodocument2", &document2)?;
            this.set("message", &message)?;
            Ok(Value::Null)
        })
        .method("getMessage", |this, _| this.get("message"))
        .method("getRefTodocument1", |this, _| this.get("refTodocument1"))
        .method("getRefTodocument2", |this, _| this.get("refTodocument2"))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\MODM81Test",
    ..TestClass::BASE
};

fn getDocumentManager(this: &Case, _: &[Value]) -> R {
    Ok(this.dm())
}

#[test]
fn testDocumentIdWithSameProxyId() {
    run(&TEST, "testDocumentIdWithSameProxyId", |this| {
        let dm = getDocumentManager(this, &[])?;

        let mut doc1 = new(MODM81_TEST_DOCUMENT, &[])?;
        doc1.call("setName", args!["Document1"])?;

        let doc2 = new(MODM81_TEST_DOCUMENT, &[])?;
        doc2.call("setName", args!["Document2"])?;

        dm.call("persist", args![doc1])?;
        dm.call("persist", args![doc2])?;
        dm.call("flush", &[])?;

        let embedded = new(MODM81_TEST_EMBEDDED_DOCUMENT, args![doc1, doc2, "Test1"])?;
        doc1.call("setEmbeddedDocuments", args![array![embedded]])?;
        doc2.call("setEmbeddedDocuments", args![array![embedded]])?;

        dm.call("flush", &[])?;
        dm.call("clear", &[])?;

        doc1 = dm.call(
            "find",
            args![MODM81_TEST_DOCUMENT, doc1.call("getId", &[])?],
        )?;
        doc1.call("setName", args!["Document1Change"])?;

        assert_same(
            &doc1,
            doc1.call("getEmbeddedDocuments", &[])?
                .call("get", args![0])?
                .call("getRefTodocument1", &[])?,
        );

        dm.call("flush", &[])?;
        dm.call("clear", &[])?;

        doc1 = dm.call(
            "find",
            args![MODM81_TEST_DOCUMENT, doc1.call("getId", &[])?],
        )?;
        assert_not_null(&doc1);
        assert_equals("Document1Change", doc1.call("getName", &[])?);

        doc1.call("getEmbeddedDocuments", &[])?
            .call("get", args![0])?
            .call("getRefTodocument1", &[])?
            .call("setName", args!["Document1ProxyChange"])?;

        dm.call("flush", &[])?;
        dm.call("clear", &[])?;

        doc1 = dm.call(
            "find",
            args![MODM81_TEST_DOCUMENT, doc1.call("getId", &[])?],
        )?;
        assert_equals("Document1ProxyChange", doc1.call("getName", &[])?);
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1418Test.php

use crate::php::*;

const GH1418_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1418Document";
const QUERY_HINT_READ_ONLY: i64 = 5;
const GH1418_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1418Embedded";

/// The classes of the file.
pub fn declare() {
    class(GH1418_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "none" }))
        .property(
            property("embedOne").attribute("EmbedOne", named! { targetDocument: GH1418_EMBEDDED }),
        )
        .property(
            property("embedMany")
                .attribute("EmbedMany", named! { targetDocument: GH1418_EMBEDDED }),
        )
        .declare();
    class(GH1418_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("id")
                .attribute("Id", named! { strategy: "none", r#type: "int" })
                .attribute("AlsoLoad", named! { value: "sourceId" }),
        )
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1418Test",
    ..TestClass::BASE
};

#[test]
fn testManualHydrateAndMerge() {
    run(&TEST, "testManualHydrateAndMerge", |this| {
        let mut document = new(GH1418_DOCUMENT, &[])?;
        this.dm().call("getHydratorFactory", &[])?.call("hydrate", args![document, array! { "_id" => 1, "name" => "maciej", "embedOne" => array! { "name" => "maciej", "sourceId" => 1 }, "embedMany" => array![array! { "name" => "maciej", "sourceId" => 2 }] }, array! { QUERY_HINT_READ_ONLY => true }])?;

        assert_equals(1, document.get("embedOne")?.get("id")?);
        assert_equals(2, document.get("embedMany")?.call("first", &[])?.get("id")?);

        this.dm().call("merge", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![GH1418_DOCUMENT])?
            .call("find", args![1])?;
        assert_equals(1, document.get("id")?);
        assert_equals("maciej", document.get("embedOne")?.get("name")?);
        assert_equals(1, document.get("embedOne")?.get("id")?);
        assert_equals(1, document.get("embedMany")?.call("count", &[])?);
        assert_equals(
            "maciej",
            document.get("embedMany")?.call("first", &[])?.get("name")?,
        );
        assert_equals(2, document.get("embedMany")?.call("first", &[])?.get("id")?);
        Ok(())
    });
}

#[test]
fn testReadDocumentAndManage() {
    run(&TEST, "testReadDocumentAndManage", |this| {
        let mut document = new(GH1418_DOCUMENT, &[])?;
        document.set("id", 1)?;

        let embedded = new(GH1418_EMBEDDED, &[])?;
        embedded.set("id", 1)?;
        embedded.set("name", "maciej")?;

        document.set("embedOne", clone_object(&embedded)?)?;
        document.write(
            &[property_step("embedMany"), Step::Push],
            clone_object(&embedded)?,
        )?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("createQueryBuilder", args![GH1418_DOCUMENT])?
            .call("readOnly", args![true])?
            .call("field", args!["id"])?
            .call("equals", args![1])?
            .call("getQuery", &[])?
            .call("getSingleResult", &[])?;

        assert_equals(1, document.get("id")?);
        assert_equals("maciej", document.get("embedOne")?.get("name")?);
        assert_equals(1, document.get("embedOne")?.get("id")?);
        assert_equals(1, document.get("embedMany")?.call("count", &[])?);
        assert_equals(
            "maciej",
            document.get("embedMany")?.call("first", &[])?.get("name")?,
        );
        assert_equals(1, document.get("embedMany")?.call("first", &[])?.get("id")?);

        document = this.dm().call("merge", args![document])?;

        document.get("embedOne")?.set("name", "alcaeus")?;
        document.get("embedMany")?.at(0)?.set("name", "alcaeus")?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![GH1418_DOCUMENT])?
            .call("find", args![1])?;
        assert_equals(1, document.get("id")?);
        assert_equals("alcaeus", document.get("embedOne")?.get("name")?);
        assert_equals(1, document.get("embedOne")?.get("id")?);
        assert_equals(1, document.get("embedMany")?.call("count", &[])?);
        assert_equals(
            "alcaeus",
            document.get("embedMany")?.call("first", &[])?.get("name")?,
        );
        assert_equals(1, document.get("embedMany")?.call("first", &[])?.get("id")?);

        document.write(
            &[property_step("embedMany"), Step::Push],
            clone_object(&embedded)?,
        )?;

        document = this.dm().call("merge", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        document = this
            .dm()
            .call("getRepository", args![GH1418_DOCUMENT])?
            .call("find", args![1])?;
        assert_equals(1, document.get("id")?);
        assert_equals("alcaeus", document.get("embedOne")?.get("name")?);
        assert_equals(2, document.get("embedMany")?.call("count", &[])?);
        assert_equals(
            "maciej",
            document.get("embedMany")?.call("last", &[])?.get("name")?,
        );
        Ok(())
    });
}

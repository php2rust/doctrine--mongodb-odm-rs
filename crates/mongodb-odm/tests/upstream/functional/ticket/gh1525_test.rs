//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1525Test.php

use crate::php::*;

const GH1525_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1525Embedded";
const GH1525_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1525Document";
const UUID_GENERATOR: &str = "Doctrine\\ODM\\MongoDB\\Id\\UuidGenerator";
const GH1525_DOCUMENT_ID_STRATEGY_NONE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1525DocumentIdStrategyNone";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH1525_DOCUMENT)
        .attribute("Document", named! { collection: "document_test" })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("embedded").attribute("EmbedOne", named! { targetDocument: GH1525_EMBEDDED }),
        )
        .property(
            property("embedMany")
                .attribute("EmbedMany", named! { targetDocument: GH1525_EMBEDDED }),
        )
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            this.set("embedMany", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH1525_DOCUMENT_ID_STRATEGY_NONE)
        .attribute(
            "Document",
            named! { collection: "document_test_with_auto_ids" },
        )
        .property(property("id").attribute("Id", named! { strategy: "NONE" }))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(
            property("embedded").attribute("EmbedOne", named! { targetDocument: GH1525_EMBEDDED }),
        )
        .method("__construct", |this, a| {
            let id = param(a, 0);
            let name = param(a, 1);
            this.set("id", &id)?;
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
    class(GH1525_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .method("__construct", |this, a| {
            let name = param(a, 0);
            this.set("name", &name)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1525Test",
    ..TestClass::BASE
};

#[test]
fn testEmbedCloneTwoFlushesPerDocument() {
    run(&TEST, "testEmbedCloneTwoFlushesPerDocument", |this| {
        let mut i = Value::Null;
        let embedded = new(GH1525_EMBEDDED, args!["embedded"])?;

        let embed_many = new(GH1525_EMBEDDED, args!["embedMany"])?;

        {
            i = 0.to_value();
            while ops::compare(&i.clone(), &2.to_value()).is_lt() {
                let parent = new(GH1525_DOCUMENT, args![format!("test{}", text(&i))])?;
                this.dm().call("persist", args![parent])?;
                this.dm().call("flush", &[])?;

                parent.set("embedded", &embedded)?;
                parent.get("embedMany")?.call("add", args![embed_many])?;
                this.dm().call("flush", &[])?;
                i = ops::add(&i.clone(), &Value::Int(1))?;
            }
        }

        this.dm().call("clear", &[])?;

        {
            i = 0.to_value();
            while ops::compare(&i.clone(), &2.to_value()).is_lt() {
                let test = this
                    .dm()
                    .call("getRepository", args![GH1525_DOCUMENT])?
                    .call(
                        "findOneBy",
                        args![array! { "name" => format!("test{}", text(&i)) }],
                    )?;

                assert_instance_of(GH1525_DOCUMENT, &test);

                assert_instance_of(GH1525_EMBEDDED, test.get("embedded")?);
                assert_same(test.get("embedded")?.get("name")?, embedded.get("name")?);

                assert_count(1, test.get("embedMany")?);
                assert_instance_of(GH1525_EMBEDDED, test.get("embedMany")?.at(0)?);
                assert_same(
                    test.get("embedMany")?.at(0)?.get("name")?,
                    embed_many.get("name")?,
                );
                i = ops::add(&i.clone(), &Value::Int(1))?;
            }
        }
        Ok(())
    });
}

#[test]
fn testEmbedCloneWithIdStrategyNoneOnParentAndEarlyPersist() {
    run(
        &TEST,
        "testEmbedCloneWithIdStrategyNoneOnParentAndEarlyPersist",
        |this| {
            let mut i = Value::Null;
            let uuid_gen = new(UUID_GENERATOR, &[])?;
            let embedded = new(GH1525_EMBEDDED, args!["embedded"])?;

            let count_value = 2.to_value();
            {
                i = 0.to_value();
                while ops::compare(&i.clone(), &count_value.clone()).is_lt() {
                    let parent = new(
                        GH1525_DOCUMENT_ID_STRATEGY_NONE,
                        args![
                            uuid_gen.call("generateV4", &[])?,
                            format!("test{}", text(&i))
                        ],
                    )?;
                    this.dm().call("persist", args![parent])?;
                    parent.set("embedded", &embedded)?;
                    this.dm().call("flush", &[])?;
                    i = ops::add(&i.clone(), &Value::Int(1))?;
                }
            }

            this.dm().call("clear", &[])?;

            {
                i = 0.to_value();
                while ops::compare(&i.clone(), &count_value.clone()).is_lt() {
                    let test = this
                        .dm()
                        .call("getRepository", args![GH1525_DOCUMENT_ID_STRATEGY_NONE])?
                        .call(
                            "findOneBy",
                            args![array! { "name" => format!("test{}", text(&i)) }],
                        )?;

                    assert_instance_of(GH1525_DOCUMENT_ID_STRATEGY_NONE, &test);

                    assert_instance_of(GH1525_EMBEDDED, test.get("embedded")?);
                    assert_same(test.get("embedded")?.get("name")?, embedded.get("name")?);
                    i = ops::add(&i.clone(), &Value::Int(1))?;
                }
            }
            Ok(())
        },
    );
}

#[test]
fn testEmbedCloneWithIdStrategyNoneOnParentAndLatePersist() {
    run(
        &TEST,
        "testEmbedCloneWithIdStrategyNoneOnParentAndLatePersist",
        |this| {
            let mut i = Value::Null;
            let uuid_gen = new(UUID_GENERATOR, &[])?;
            let embedded = new(GH1525_EMBEDDED, args!["embedded"])?;

            let count_value = 2.to_value();
            {
                i = 0.to_value();
                while ops::compare(&i.clone(), &count_value.clone()).is_lt() {
                    let parent = new(
                        GH1525_DOCUMENT_ID_STRATEGY_NONE,
                        args![
                            uuid_gen.call("generateV4", &[])?,
                            format!("test{}", text(&i))
                        ],
                    )?;
                    parent.set("embedded", &embedded)?;
                    this.dm().call("persist", args![parent])?;
                    this.dm().call("flush", &[])?;
                    i = ops::add(&i.clone(), &Value::Int(1))?;
                }
            }

            this.dm().call("clear", &[])?;

            {
                i = 0.to_value();
                while ops::compare(&i.clone(), &count_value.clone()).is_lt() {
                    let test = this
                        .dm()
                        .call("getRepository", args![GH1525_DOCUMENT_ID_STRATEGY_NONE])?
                        .call(
                            "findOneBy",
                            args![array! { "name" => format!("test{}", text(&i)) }],
                        )?;

                    assert_instance_of(GH1525_DOCUMENT_ID_STRATEGY_NONE, &test);

                    assert_instance_of(GH1525_EMBEDDED, test.get("embedded")?);
                    assert_same(test.get("embedded")?.get("name")?, embedded.get("name")?);
                    i = ops::add(&i.clone(), &Value::Int(1))?;
                }
            }
            Ok(())
        },
    );
}

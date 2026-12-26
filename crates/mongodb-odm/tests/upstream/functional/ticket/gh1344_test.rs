//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH1344Test.php

use crate::php::{test_case as base, *};

const GH1344_MAIN: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1344Main";
const COMMAND_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\CommandException";
const GH1344_LONG_INDEX_NAME: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1344LongIndexName";
const GH1344_EMBEDDED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1344Embedded";
const GH1344_EMBEDDED_NESTED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1344EmbeddedNested";
const GH1344_LONG_INDEX_NAME_EMBEDDED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1344LongIndexNameEmbedded";

/// The classes of the file.
pub fn declare() {
    class(GH1344_MAIN)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("embedded1").attribute("EmbedOne", named! { targetDocument: GH1344_EMBEDDED }),
        )
        .property(
            property("embedded2").attribute("EmbedOne", named! { targetDocument: GH1344_EMBEDDED }),
        )
        .declare();
    class(GH1344_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .attribute(
            "Index",
            named! { keys: array! { "property" => "asc" }, name: "embedded" },
        )
        .property(property("property").attribute("Field", named! {}))
        .property(property("embedded").attribute(
            "EmbedOne",
            named! { targetDocument: GH1344_EMBEDDED_NESTED },
        ))
        .declare();
    class(GH1344_EMBEDDED_NESTED)
        .attribute("EmbeddedDocument", named! {})
        .attribute(
            "Index",
            named! { keys: array! { "property" => "asc" }, name: "nested" },
        )
        .property(property("property").attribute("Field", named! {}))
        .declare();
    class(GH1344_LONG_INDEX_NAME)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embedded1").attribute(
            "EmbedOne",
            named! { targetDocument: GH1344_LONG_INDEX_NAME_EMBEDDED },
        ))
        .declare();
    class(GH1344_LONG_INDEX_NAME_EMBEDDED)
        .attribute("EmbeddedDocument", named! {})
        .attribute("Index", named! { keys: array! { "property" => "asc" }, name: "this_is_a_really_long_name_that_will_cause_problems_for_whoever_tries_to_use_it_whether_in_an_embedded_field_or_not" })
        .property(property("property")
            .attribute("Field", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH1344Test",
    ..TestClass::BASE
};

#[test]
fn testGeneratingIndexesDoesNotThrowException() {
    run(
        &TEST,
        "testGeneratingIndexesDoesNotThrowException",
        |this| {
            let indexes = this
                .dm()
                .call("getSchemaManager", &[])?
                .call("getDocumentIndexes", args![GH1344_MAIN])?;
            assert_count(4, &indexes);
            assert_same(
                "embedded1_embedded",
                indexes.at(0)?.at("options")?.at("name")?,
            );
            assert_same(
                "embedded1_embedded_nested",
                indexes.at(1)?.at("options")?.at("name")?,
            );
            assert_same(
                "embedded2_embedded",
                indexes.at(2)?.at("options")?.at("name")?,
            );
            assert_same(
                "embedded2_embedded_nested",
                indexes.at(3)?.at("options")?.at("name")?,
            );

            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentIndexes", args![GH1344_MAIN])?;
            Ok(())
        },
    );
}

#[test]
fn testGeneratingIndexesWithTooLongIndexNameThrowsExceptionBeforeMongoDB42() {
    run(
        &TEST,
        "testGeneratingIndexesWithTooLongIndexNameThrowsExceptionBeforeMongoDB42",
        |this| {
            base::skipOnMongoDB42(
                this,
                args!["Index name restrictions were removed in MongoDB 4.2."],
            )?;
            expect_exception(COMMAND_EXCEPTION)
                .message_matches(
                    "#GH1344LongIndexName.\\$embedded1_this_is_a_really_long_name_that#",
                )
                .thrown_by(|| {
                    this.dm()
                        .call("getSchemaManager", &[])?
                        .call("ensureDocumentIndexes", args![GH1344_LONG_INDEX_NAME])?;
                    Ok(())
                })?;
            Ok(())
        },
    );
}

#[test]
fn testGeneratingIndexesWithLongIndexNameDoesNotThrowExceptionAfterMongoDB42() {
    run(
        &TEST,
        "testGeneratingIndexesWithLongIndexNameDoesNotThrowExceptionAfterMongoDB42",
        |this| {
            base::requireMongoDB42(
                this,
                args!["Index name length is limited before MongoDB 4.2."],
            )?;

            let indexes = this
                .dm()
                .call("getSchemaManager", &[])?
                .call("getDocumentIndexes", args![GH1344_LONG_INDEX_NAME])?;
            assert_count(1, &indexes);
            assert_same(
                "embedded1_this_is_a_really_long_name_that_will_cause_problems_for_whoever_tries_to_use_it_whether_in_an_embedded_field_or_not",
                indexes.at(0)?.at("options")?.at("name")?,
            );

            this.dm()
                .call("getSchemaManager", &[])?
                .call("ensureDocumentIndexes", args![GH1344_LONG_INDEX_NAME])?;
            Ok(())
        },
    );
}

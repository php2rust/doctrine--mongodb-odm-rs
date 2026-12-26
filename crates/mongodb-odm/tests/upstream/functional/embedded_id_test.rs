//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/EmbeddedIdTest.php

use crate::php::*;

const DEFAULT_ID_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DefaultIdEmbeddedDocument";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const EMBEDDED_STRATEGY_NONE_ID_TEST_USER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedStrategyNoneIdTestUser";
const DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DefaultIdStrategyNoneEmbeddedDocument";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const EMBEDDED_ID_TEST_USER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedIdTestUser";

/// The classes of the file.
pub fn declare() {
    class(EMBEDDED_ID_TEST_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embedOne").attribute(
            "EmbedOne",
            named! { targetDocument: DEFAULT_ID_EMBEDDED_DOCUMENT },
        ))
        .property(property("embedMany").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: DEFAULT_ID_EMBEDDED_DOCUMENT },
        ))
        .declare();
    class(EMBEDDED_STRATEGY_NONE_ID_TEST_USER)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("embedOne").attribute(
            "EmbedOne",
            named! { targetDocument: DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT },
        ))
        .property(property("embedMany").default(array![]).attribute(
            "EmbedMany",
            named! { targetDocument: DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT },
        ))
        .declare();
    class(DEFAULT_ID_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(property("id").attribute("Id", named! { strategy: "none" }))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\EmbeddedIdTest",
    ..TestClass::BASE
};

#[test]
fn testEmbeddedIdsAreGenerated() {
    run(&TEST, "testEmbeddedIdsAreGenerated", |this| {
        let test = new(DEFAULT_ID_EMBEDDED_DOCUMENT, &[])?;

        this.dm().call("persist", args![test])?;

        assert_not_null(test.get("id")?);
        Ok(())
    });
}

#[test]
fn testEmbeddedIdsAreNotOverwritten() {
    run(&TEST, "testEmbeddedIdsAreNotOverwritten", |this| {
        let id = text(&new(OBJECT_ID, &[])?).to_value();
        let test = new(DEFAULT_ID_EMBEDDED_DOCUMENT, &[])?;
        test.set("id", &id)?;

        this.dm().call("persist", args![test])?;

        assert_equals(&id, test.get("id")?);
        Ok(())
    });
}

#[test]
fn testEmbedOneDocumentWithMissingIdentifier() {
    run(&TEST, "testEmbedOneDocumentWithMissingIdentifier", |this| {
        let user = new(EMBEDDED_STRATEGY_NONE_ID_TEST_USER, &[])?;
        user.set(
            "embedOne",
            new(DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT, &[])?,
        )?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION).message(format!("Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DefaultIdStrategyNoneEmbeddedDocument uses NONE identifier generation strategy but no identifier was provided when persisting.")).thrown_by(|| {
            this.dm().call("persist", args![user])?;
            Ok(())
        })?;
        Ok(())
    });
}

#[test]
fn testEmbedManyDocumentWithMissingIdentifier() {
    run(
        &TEST,
        "testEmbedManyDocumentWithMissingIdentifier",
        |this| {
            let mut user = new(EMBEDDED_STRATEGY_NONE_ID_TEST_USER, &[])?;
            user.write(
                &[property_step("embedMany"), Step::Push],
                new(DEFAULT_ID_STRATEGY_NONE_EMBEDDED_DOCUMENT, &[])?,
            )?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION).message(format!("Doctrine\\ODM\\MongoDB\\Tests\\Functional\\DefaultIdStrategyNoneEmbeddedDocument uses NONE identifier generation strategy but no identifier was provided when persisting.")).thrown_by(|| {
                this.dm().call("persist", args![user])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

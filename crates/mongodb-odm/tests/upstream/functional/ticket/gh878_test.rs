//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH878Test.php

use crate::php::*;

const UNIT_OF_WORK_STATE_DETACHED: i64 = 3;
const UNIT_OF_WORK_STATE_MANAGED: i64 = 1;
const GH878_OTHER_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH878OtherDocument";
const UNIT_OF_WORK_STATE_NEW: i64 = 2;
const GH878_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH878Document";
const GH878_SUB_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH878SubDocument";

/// The classes of the file.
pub fn declare() {
    class(GH878_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("embeddedField")
                .attribute("EmbedOne", named! { targetDocument: GH878_SUB_DOCUMENT }),
        )
        .declare();
    class(GH878_SUB_DOCUMENT)
        .attribute("EmbeddedDocument", named! {})
        .property(
            property("some")
                .default("2")
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();
    class(GH878_OTHER_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH878Test",
    ..TestClass::BASE
};

#[test]
fn testSPLObjectHashCollisionOnDoubleMerge() {
    run(&TEST, "testSPLObjectHashCollisionOnDoubleMerge", |this| {
        let document = getPersistedButDetachedDocument(this, &[])?;

        // should be detached as coming from cache
        let mut state = this.uow().call("getDocumentState", args![document])?;
        assert_equals(UNIT_OF_WORK_STATE_DETACHED, &state);

        // clear to have again clear state
        this.dm().call("clear", &[])?;

        // merge + flush twice the same detached document
        let first = this.dm().call("merge", args![document])?;
        this.dm().call("flush", &[])?;

        state = this.uow().call("getDocumentState", args![first])?;
        assert_equals(UNIT_OF_WORK_STATE_MANAGED, &state);

        let second = this.dm().call("merge", args![document])?;
        this.dm().call("flush", &[])?;

        state = this.uow().call("getDocumentState", args![second])?;
        assert_equals(UNIT_OF_WORK_STATE_MANAGED, &state);

        let some_other_document = new(GH878_OTHER_DOCUMENT, &[])?;

        state = this
            .uow()
            .call("getDocumentState", args![some_other_document])?;
        assert_equals(UNIT_OF_WORK_STATE_NEW, &state);
        Ok(())
    });
}

fn getPersistedButDetachedDocument(this: &Case, _: &[Value]) -> R {
    let document = new(GH878_DOCUMENT, &[])?;
    document.set("embeddedField", new(GH878_SUB_DOCUMENT, &[])?)?;

    this.dm().call("persist", args![document])?;
    this.dm().call("flush", &[])?;

    // clear here to simulate a cache
    this.dm().call("clear", &[])?;

    Ok(document.clone())
}

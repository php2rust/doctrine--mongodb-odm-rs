//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH850Test.php

use crate::php::*;

const GH850_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH850Document";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";

/// The classes of the file.
pub fn declare() {
    class(GH850_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("refs")
                .default("")
                .attribute("ReferenceOne", named! {}),
        )
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH850Test",
    ..TestClass::BASE
};

#[test]
fn testPersistWrongReference() {
    run(&TEST, "testPersistWrongReference", |this| {
        let d = new(GH850_DOCUMENT, &[])?;
        this.dm().call("persist", args![d])?;
        expect_exception(INVALID_ARGUMENT_EXCEPTION).message(r#"Expected object, found "" in Doctrine\ODM\MongoDB\Tests\Functional\Ticket\GH850Document::refs"#).thrown_by(|| {
this.dm().call("flush", &[])?;
Ok(())
})?;
        Ok(())
    });
}

//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/IncrementUpsertTest.php

use crate::php::*;

const INCREMENT_UPSERT_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\IncrementUpsertDocument";

/// The classes of the file.
pub fn declare() {
    class(INCREMENT_UPSERT_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "none" }))
        .property(property("amount").attribute(
            "Field",
            named! { r#type: "decimal128", strategy: "increment" },
        ))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\IncrementUpsertTest",
    ..TestClass::BASE
};

#[test]
fn testDecimal128IncrementOnUpsertWithoutPersistedValue() {
    run(
        &TEST,
        "testDecimal128IncrementOnUpsertWithoutPersistedValue",
        |this| {
            let mut document = new(INCREMENT_UPSERT_DOCUMENT, &[])?;
            document.set("id", "increment-upsert")?;
            document.set("amount", "5")?;

            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            document = this
                .dm()
                .call("find", args![INCREMENT_UPSERT_DOCUMENT, "increment-upsert"])?;

            assert_instance_of(INCREMENT_UPSERT_DOCUMENT, &document);
            assert_same("5", document.get("amount")?);
            Ok(())
        },
    );
}

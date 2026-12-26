//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH520Test.php

use crate::php::{test_case as base, *};

const GH520_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH520Document";

/// The classes of the file.
pub fn declare() {
    class(GH520_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("ref").attribute(
            "ReferenceOne",
            named! { targetDocument: GH520_DOCUMENT, cascade: array!["persist"] },
        ))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH520Test",
    ..TestClass::BASE
};

#[test]
fn testPrimeWithGetSingleResult() {
    run(&TEST, "testPrimeWithGetSingleResult", |this| {
        let mut document = new(GH520_DOCUMENT, &[])?;
        document.set("ref", new(GH520_DOCUMENT, &[])?)?;

        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let query = this
            .dm()
            .call("createQueryBuilder", args![GH520_DOCUMENT])?
            .call("field", args!["id"])?
            .call("equals", args![document.get("id")?])?
            .call("field", args!["ref"])?
            .call("prime", args![true])?
            .call("getQuery", &[])?;

        document = query.call("getSingleResult", &[])?;

        assert_instance_of(GH520_DOCUMENT, &document);
        assert_true(base::isLazyObject(this, args![document.get("ref")?])?);
        assert_false(
            this.uow()
                .call("isUninitializedObject", args![document.get("ref")?])?,
        );
        Ok(())
    });
}

#[test]
fn testPrimeWithGetSingleResultWillNotPrimeEntireResultSet() {
    run(
        &TEST,
        "testPrimeWithGetSingleResultWillNotPrimeEntireResultSet",
        |this| {
            let primed_ids = Reference::default();
            let document1 = new(GH520_DOCUMENT, &[])?;
            let document2 = new(GH520_DOCUMENT, &[])?;
            let document3 = new(GH520_DOCUMENT, &[])?;
            let document4 = new(GH520_DOCUMENT, &[])?;

            document1.set("ref", &document2)?;
            document3.set("ref", &document4)?;

            this.dm().call("persist", args![document1])?;
            this.dm().call("persist", args![document3])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            primed_ids.assign(Value::Null);
            let primer = {
                let primed_ids = primed_ids.clone();
                closure(move |a| {
                    let dm = param(a, 0);
                    let class_value = param(a, 1);
                    let ids = param(a, 2);
                    let hints = param(a, 3);
                    primed_ids.assign(ids.clone());
                    Ok(Value::Null)
                })
            };

            let query = this
                .dm()
                .call("createQueryBuilder", args![GH520_DOCUMENT])?
                .call("field", args!["ref"])?
                .call("exists", args![true])?
                .call("prime", args![primer])?
                .call("getQuery", &[])?;

            query.call("getSingleResult", &[])?;

            assert_contains(document2.get("id")?, primed_ids.value());
            assert_not_contains(document4.get("id")?, primed_ids.value());
            Ok(())
        },
    );
}

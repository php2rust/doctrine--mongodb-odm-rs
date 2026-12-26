//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/Ticket/GH852Test.php

use crate::php::{test_case as base, *};

const GH852_DOCUMENT: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH852Document";
const ITERATOR: &str = "Doctrine\\ODM\\MongoDB\\Iterator\\Iterator";
const CRITERIA: &str = "Doctrine\\Common\\Collections\\Criteria";
const BINARY_TYPE_GENERIC: i64 = 0;
const BINARY: &str = "MongoDB\\BSON\\Binary";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The classes of the file.
pub fn declare() {
    class(GH852_DOCUMENT)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! { strategy: "NONE", r#type: "custom_id" }))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("refOne").attribute(
            "ReferenceOne",
            named! { targetDocument: GH852_DOCUMENT, cascade: "all" },
        ))
        .property(property("refMany").attribute(
            "ReferenceMany",
            named! { targetDocument: GH852_DOCUMENT, cascade: "all" },
        ))
        .method("__construct", |this, _| {
            this.set("refMany", new(ARRAY_COLLECTION, &[])?)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\GH852Test",
    ..TestClass::BASE
};

#[test]
fn testA() {
    run_with(&TEST, "testA", &[provideIdGenerators], |this, a| {
        let id_generator = param(a, 0);
        let mut parent = new(GH852_DOCUMENT, &[])?;
        parent.set("id", id_generator.invoke(args!["parent"])?)?;
        parent.set("name", "parent")?;

        let child_a = new(GH852_DOCUMENT, &[])?;
        child_a.set("id", id_generator.invoke(args!["childA"])?)?;
        child_a.set("name", "childA")?;

        let child_b = new(GH852_DOCUMENT, &[])?;
        child_b.set("id", id_generator.invoke(args!["childB"])?)?;
        child_b.set("name", "childB")?;

        let child_c = new(GH852_DOCUMENT, &[])?;
        child_c.set("id", id_generator.invoke(args!["childC"])?)?;
        child_c.set("name", "childC")?;

        parent.set("refOne", &child_a)?;
        parent.write(&[property_step("refMany"), Step::Push], &child_b)?;
        parent.write(&[property_step("refMany"), Step::Push], &child_c)?;

        this.dm().call("persist", args![parent])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        parent = this.dm().call(
            "find",
            args![
                get_class(args![parent])?,
                id_generator.invoke(args!["parent"])?
            ],
        )?;
        assert_not_null(&parent);
        assert_equals(id_generator.invoke(args!["parent"])?, parent.get("id")?);
        assert_equals("parent", parent.get("name")?);

        assert_true(base::isLazyObject(this, args![parent.get("refOne")?])?);
        assert_instance_of(GH852_DOCUMENT, parent.get("refOne")?);
        assert_true(
            this.uow()
                .call("isUninitializedObject", args![parent.get("refOne")?])?,
        );
        assert_equals(
            id_generator.invoke(args!["childA"])?,
            parent.get("refOne")?.get("id")?,
        );
        assert_equals("childA", parent.get("refOne")?.get("name")?);
        assert_false(
            this.uow()
                .call("isUninitializedObject", args![parent.get("refOne")?])?,
        );

        assert_count(2, parent.get("refMany")?);

        // These proxies will be initialized when we first access the collection
        // by DocumentPersister::loadReferenceManyCollectionOwningSide().
        assert_true(base::isLazyObject(
            this,
            args![parent.get("refMany")?.at(0)?],
        )?);
        assert_instance_of(GH852_DOCUMENT, parent.get("refMany")?.at(0)?);
        assert_false(this.uow().call(
            "isUninitializedObject",
            args![parent.get("refMany")?.at(0)?],
        )?);
        assert_equals(
            id_generator.invoke(args!["childB"])?,
            parent.get("refMany")?.at(0)?.get("id")?,
        );
        assert_equals("childB", parent.get("refMany")?.at(0)?.get("name")?);

        assert_true(base::isLazyObject(
            this,
            args![parent.get("refMany")?.at(1)?],
        )?);
        assert_instance_of(GH852_DOCUMENT, parent.get("refMany")?.at(1)?);
        assert_false(this.uow().call(
            "isUninitializedObject",
            args![parent.get("refMany")?.at(1)?],
        )?);
        assert_equals(
            id_generator.invoke(args!["childC"])?,
            parent.get("refMany")?.at(1)?.get("id")?,
        );
        assert_equals("childC", parent.get("refMany")?.at(1)?.get("name")?);

        // these lines are relevant for $useKeys = false in ReferencePrimer::__construct()
        this.dm().call("clear", &[])?;
        let mut docs = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![parent])?])?
            .call("field", args!["name"])?
            .call("equals", args!["parent"])?
            .call("field", args!["refMany"])?
            .call("prime", &[])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        assert_instance_of(ITERATOR, &docs);
        assert_count(1, &docs);
        assert_count(2, docs.call("current", &[])?.get("refMany")?);

        this.dm().call("clear", &[])?;
        docs = this
            .dm()
            .call("createQueryBuilder", args![get_class(args![parent])?])?
            .call("getQuery", &[])?
            .call("execute", &[])?;
        assert_count(4, &docs);

        // these lines are relevant for $useKeys = false in DocumentRepository::matching()
        this.dm().call("clear", &[])?;
        docs = this
            .dm()
            .call("getRepository", args![get_class(args![parent])?])?
            .call("matching", args![new(CRITERIA, &[])?])?;
        assert_count(4, &docs);
        Ok(())
    });
}

fn provideIdGenerators(_: &Case, _: &[Value]) -> R {
    let bin_data_type = BINARY_TYPE_GENERIC.to_value();

    Ok(array![
        array![closure(|a| {
            let id = param(a, 0);
            Ok(array! { "foo" => id })
        })],
        array![{
            let bin_data_type = bin_data_type.clone();
            closure(move |a| {
                let id = param(a, 0);
                new(BINARY, args![id, bin_data_type])
            })
        }]
    ])
}

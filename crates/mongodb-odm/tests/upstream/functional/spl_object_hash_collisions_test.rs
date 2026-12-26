//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/SplObjectHashCollisionsTest.php

use crate::php::*;

const SPL_COL_DOC: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SplColDoc";
const SPL_COL_EMBED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SplColEmbed";
const REFLECTION_OBJECT: &str = "ReflectionObject";

/// The classes of the file.
pub fn declare() {
    class(SPL_COL_DOC)
        .attribute("Document", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .property(property("one").attribute("EmbedOne", named! {}))
        .property(
            property("many")
                .default(array![])
                .attribute("EmbedMany", named! {}),
        )
        .declare();
    class(SPL_COL_EMBED)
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
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\SplObjectHashCollisionsTest",
    ..TestClass::BASE
};

#[test]
fn testParentAssociationsIsCleared() {
    run_with(
        &TEST,
        "testParentAssociationsIsCleared",
        &[provideParentAssociationsIsCleared],
        |this, a| {
            let f = param(a, 0);
            let mut d = new(SPL_COL_DOC, &[])?;
            d.set("one", new(SPL_COL_EMBED, args!["d.one.v1"])?)?;
            d.write(
                &[property_step("many"), Step::Push],
                new(SPL_COL_EMBED, args!["d.many.0.v1"])?,
            )?;
            d.write(
                &[property_step("many"), Step::Push],
                new(SPL_COL_EMBED, args!["d.many.1.v1"])?,
            )?;

            this.dm().call("persist", args![d])?;
            expectCount(this, args!["parentAssociations", 3])?;
            expectCount(this, args!["embeddedDocumentsRegistry", 3])?;
            f.invoke(args![this.dm(), d])?;
            expectCount(this, args!["parentAssociations", 0])?;
            expectCount(this, args!["embeddedDocumentsRegistry", 0])?;
            Ok(())
        },
    );
}

pub fn testParentAssociationsLeftover_value(this: &Case, a: &[Value]) -> R {
    let f = param(a, 0);
    let leftover = param(a, 1);
    let mut d = new(SPL_COL_DOC, &[])?;
    d.set("one", new(SPL_COL_EMBED, args!["d.one.v1"])?)?;
    d.write(
        &[property_step("many"), Step::Push],
        new(SPL_COL_EMBED, args!["d.many.0.v1"])?,
    )?;
    d.write(
        &[property_step("many"), Step::Push],
        new(SPL_COL_EMBED, args!["d.many.1.v1"])?,
    )?;
    this.dm().call("persist", args![d])?;
    d.set("one", new(SPL_COL_EMBED, args!["d.one.v2"])?)?;
    this.dm().call("flush", &[])?;

    expectCount(this, args!["parentAssociations", 4])?;
    expectCount(this, args!["embeddedDocumentsRegistry", 4])?;
    f.invoke(args![this.dm(), d])?;
    expectCount(this, args!["parentAssociations", leftover])?;
    expectCount(this, args!["embeddedDocumentsRegistry", leftover])?;
    Ok(Value::Null)
}

#[test]
fn testParentAssociationsLeftover() {
    run_with(
        &TEST,
        "testParentAssociationsLeftover",
        &[provideParentAssociationsIsCleared],
        |this, a| {
            testParentAssociationsLeftover_value(this, &[])?;
            Ok(())
        },
    );
}

fn provideParentAssociationsIsCleared(_: &Case, _: &[Value]) -> R {
    Ok(array![
        array![
            closure(|a| {
                let dm = param(a, 0);
                dm.call("clear", &[])?;
                Ok(Value::Null)
            }),
            0
        ],
        array![
            closure(|a| {
                let dm = param(a, 0);
                let doc = param(a, 1);
                dm.call("detach", args![doc])?;
                Ok(Value::Null)
            }),
            1
        ]
    ])
}

#[test]
fn testParentAssociationsLeftoverPartialClear() {
    run(
        &TEST,
        "testParentAssociationsLeftoverPartialClear",
        |this| {
            testParentAssociationsLeftover_value(
                this,
                args![
                    closure(|a| {
                        let dm = param(a, 0);
                        dm.call("clear", args![SPL_COL_DOC])?;
                        Ok(Value::Null)
                    }),
                    1
                ],
            )?;
            Ok(())
        },
    );
}

fn expectCount(this: &Case, a: &[Value]) -> R {
    let prop = param(a, 0);
    let expected = param(a, 1);
    let ro = new(REFLECTION_OBJECT, args![this.uow()])?;
    let rp = ro.call("getProperty", args![prop])?;
    assert_count(&expected, rp.call("getValue", args![this.uow()])?);
    Ok(Value::Null)
}
